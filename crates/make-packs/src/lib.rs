//! Picks exercises for mate and tactics from the Lichess puzzle database. Every
//! solution is checked with the chess rules.

mod engine;
mod exchanges;

use std::{
    collections::HashSet,
    fmt,
    io::{self, BufRead},
};

use cozy_chess::{Board, Move, Piece, util};
use trainer::Level;

pub use engine::Engine;
pub use exchanges::{pick_exchanges, pick_trades};

/// What an exercise trains.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Motif {
    MateInOne,
    MateInTwo,
    DefendAgainstMate,
    Fork,
    Pin,
    Skewer,
    DiscoveredAttack,
}

impl Motif {
    pub const ALL: [Self; 7] = [
        Self::MateInOne,
        Self::MateInTwo,
        Self::DefendAgainstMate,
        Self::Fork,
        Self::Pin,
        Self::Skewer,
        Self::DiscoveredAttack,
    ];

    /// The name used in file names.
    pub fn name(self) -> &'static str {
        match self {
            Self::MateInOne => "mate-in-one",
            Self::MateInTwo => "mate-in-two",
            Self::DefendAgainstMate => "defend-against-mate",
            Self::Fork => "fork",
            Self::Pin => "pin",
            Self::Skewer => "skewer",
            Self::DiscoveredAttack => "discovered-attack",
        }
    }
}

/// A position and the moves to play in it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Exercise {
    /// The id of the Lichess puzzle.
    pub id: String,
    /// The position before the first of `moves`.
    pub fen: String,
    /// The opponent's last move, then the solution, as in `e2e4 e7e5`. Only the
    /// solution for a missed defence, since the last move is not known.
    pub moves: String,
    /// Whether the rules cannot tell that the solution is right. A missed defence
    /// may be hopeless, and in tactics other moves may be good too.
    pub needs_engine: bool,
}

/// A row in a pack.
impl fmt::Display for Exercise {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{},{},{}", self.id, self.fen, self.moves)
    }
}

/// The exercises with one Motif at one Level.
pub struct Exercises {
    pub motif: Motif,
    pub level: Level,
    pub exercises: Vec<Exercise>,
}

/// Picks exercises from the puzzle database, at most `most` of a Motif at each
/// Level. The ids of Lichess are random, so the order of the database is a mix.
pub fn pick(csv: impl BufRead, most: impl Fn(Motif) -> usize) -> io::Result<Vec<Exercises>> {
    let mut picked = vec![];
    for motif in Motif::ALL {
        picked.extend(Level::ALL.map(|level| Exercises {
            motif,
            level,
            exercises: vec![],
        }));
    }
    let mut positions = HashSet::new();
    for (index, line) in csv.lines().enumerate() {
        let line = line?;
        if index == 0 {
            // Another order of the columns would make other filters.
            if !line.starts_with(HEADER) {
                return Err(invalid(format!("Unknown columns: {line}")));
            }
            continue;
        }
        let puzzle = Puzzle::read(&line)
            .ok_or_else(|| invalid(format!("Line {} is not a puzzle: {line}", index + 1)))?;
        let Some(level) = puzzle.level() else {
            continue;
        };
        // A puzzle gives one exercise, so that no id is used twice.
        let found = puzzle.missed_defence().or_else(|| {
            let popular = puzzle.is_popular().then_some(&puzzle)?;
            popular.exercise().or_else(|| popular.tactic())
        });
        let Some((motif, exercise, position)) = found else {
            continue;
        };
        let Some(group) = picked
            .iter_mut()
            .find(|group| group.motif == motif && group.level == level)
        else {
            continue;
        };
        if group.exercises.len() < most(motif) && positions.insert(position) {
            group.exercises.push(exercise);
        }
    }
    Ok(picked)
}

const HEADER: &str = "PuzzleId,FEN,Moves,Rating,RatingDeviation,Popularity,NbPlays,Themes";

fn invalid(message: String) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message)
}

/// A row in the puzzle database.
struct Puzzle<'a> {
    id: &'a str,
    fen: &'a str,
    moves: &'a str,
    rating: u32,
    deviation: u32,
    popularity: i32,
    plays: u32,
    themes: &'a str,
}

impl<'a> Puzzle<'a> {
    fn read(line: &'a str) -> Option<Self> {
        let mut fields = line.split(',');
        Some(Self {
            id: fields.next()?,
            fen: fields.next()?,
            moves: fields.next()?,
            rating: fields.next()?.parse().ok()?,
            deviation: fields.next()?.parse().ok()?,
            popularity: fields.next()?.parse().ok()?,
            plays: fields.next()?.parse().ok()?,
            themes: fields.next()?,
        })
    }

    /// Whether enough players have shown that the puzzle is good.
    fn is_popular(&self) -> bool {
        self.popularity >= 90 && self.plays >= 500
    }

    /// The Level the puzzle suits. `None` if it is too hard, or the rating is
    /// not sure.
    fn level(&self) -> Option<Level> {
        if self.deviation > 90 {
            return None;
        }
        // Lichess rates puzzles on a scale of their own, not the one for games.
        match self.rating {
            ..1000 => Some(Level::Beginner),
            1000..1400 => Some(Level::Improving),
            1400..1800 => Some(Level::Experienced),
            _ => None,
        }
    }

    fn has_theme(&self, name: &str) -> bool {
        self.themes.split(' ').any(|theme| theme == name)
    }

    /// The Motif to check the puzzle for, before any tactic.
    fn motif(&self) -> Motif {
        if self.has_theme("mateIn1") {
            Motif::MateInOne
        } else if self.has_theme("mateIn2") {
            Motif::MateInTwo
        } else {
            Motif::DefendAgainstMate
        }
    }

    /// The exercise for mate, and a number for the position the player sees.
    /// `None` if the chess rules do not confirm the solution.
    fn exercise(&self) -> Option<(Motif, Exercise, u64)> {
        let motif = self.motif();
        let mut moves: Vec<_> = self.moves.split(' ').collect();
        if motif == Motif::DefendAgainstMate {
            // What comes after the defence is another exercise.
            moves.truncate(2);
        }
        let (last, solution) = moves.split_first()?;
        let position = play(&Board::from_fen(self.fen, false).ok()?, last)?;
        let is_right = match (motif, solution) {
            (Motif::MateInOne, [mate]) => is_mate(&play_as_player(&position, mate)?),
            (Motif::MateInTwo, [first, answer, mate]) => {
                let after_first = play_as_player(&position, first)?;
                let after_answer = play(&after_first, answer)?;
                is_mate(&play_as_player(&after_answer, mate)?)
                    && forces_mate(&after_first)
                    && after_moves(&position).filter(forces_mate).count() == 1
            }
            // Lichess tells that the move is good, and the rules that no other
            // move stops the mate. The theme `defensiveMove` is wider.
            (Motif::DefendAgainstMate, [defence]) => {
                let after_defence = play_as_player(&position, defence)?;
                can_mate(&position.null_move()?)
                    && !can_mate(&after_defence)
                    && after_moves(&position)
                        .filter(|after| !can_mate(after))
                        .count()
                        == 1
            }
            _ => false,
        };
        let exercise = Exercise {
            id: self.id.into(),
            fen: self.fen.into(),
            moves: moves.join(" "),
            needs_engine: false,
        };
        is_right.then(|| (motif, exercise, position.hash()))
    }

    /// The exercise for the tactic that both Lichess and the rules find. `None`
    /// also for mates, since the app takes every mate as right.
    fn tactic(&self) -> Option<(Motif, Exercise, u64)> {
        if self.motif() != Motif::DefendAgainstMate {
            return None;
        }
        let (last, solution) = self.moves.split_once(' ')?;
        let position = play(&Board::from_fen(self.fen, false).ok()?, last)?;
        let found = trainer::tactic(&position.to_string(), solution)?;
        let motif = Motif::ALL
            .into_iter()
            .find(|it| it.name() == found.name())?;
        let themes: &[_] = match motif {
            // An attack on the king has a theme of its own.
            Motif::DiscoveredAttack => &["discoveredAttack", "discoveredCheck"],
            _ => &[motif.name()],
        };
        let exercise = Exercise {
            id: self.id.into(),
            fen: self.fen.into(),
            moves: self.moves.into(),
            needs_engine: true,
        };
        themes
            .iter()
            .any(|theme| self.has_theme(theme))
            .then(|| (motif, exercise, position.hash()))
    }

    /// The position where somebody missed a threat of mate in one, and the only
    /// move that would have stopped it. The rating of the puzzle fits, since it
    /// tells how hard the same mate is to see. Its popularity says nothing about
    /// the defence, which the engine judges instead.
    fn missed_defence(&self) -> Option<(Motif, Exercise, u64)> {
        if self.motif() != Motif::MateInOne {
            return None;
        }
        let position = Board::from_fen(self.fen, false).ok()?;
        let (_, mate) = self.moves.split_once(' ')?;
        if !is_mate(&play(&position.null_move()?, mate)?) {
            return None;
        }
        let mut defences = moves(&position).filter(|(_, after)| !can_mate(after));
        let (defence, after) = defences.next()?;
        if defences.next().is_some() || is_mate(&after) {
            return None;
        }
        let defence = util::display_uci_move(&position, defence).to_string();
        play_as_player(&position, &defence)?;
        let exercise = Exercise {
            id: self.id.into(),
            fen: self.fen.into(),
            moves: defence,
            needs_engine: true,
        };
        Some((Motif::DefendAgainstMate, exercise, position.hash()))
    }
}

/// The position after a move. `None` if the move is not legal.
fn play(board: &Board, uci: &str) -> Option<Board> {
    let mut after = board.clone();
    after
        .try_play(util::parse_uci_move(board, uci).ok()?)
        .ok()?;
    Some(after)
}

/// Like `play`, but `None` also for a move that the app does not let the player
/// make: it always promotes to a queen.
fn play_as_player(board: &Board, uci: &str) -> Option<Board> {
    let promotion = uci.parse::<Move>().ok()?.promotion;
    matches!(promotion, None | Some(Piece::Queen))
        .then(|| play(board, uci))
        .flatten()
}

/// Each legal move and the position after it.
fn moves(board: &Board) -> impl Iterator<Item = (Move, Board)> {
    let mut moves = vec![];
    board.generate_moves(|more| {
        moves.extend(more);
        false
    });
    moves.into_iter().map(|played| {
        let mut after = board.clone();
        after.play_unchecked(played);
        (played, after)
    })
}

fn after_moves(board: &Board) -> impl Iterator<Item = Board> {
    moves(board).map(|(_, after)| after)
}

fn is_mate(board: &Board) -> bool {
    !board.checkers().is_empty() && !board.generate_moves(|_| true)
}

/// Whether the side to move can mate in one.
fn can_mate(board: &Board) -> bool {
    after_moves(board).any(|after| is_mate(&after))
}

/// Whether the side to move is mated, or is mated next whatever it plays.
fn forces_mate(board: &Board) -> bool {
    let mut answers = after_moves(board).peekable();
    if answers.peek().is_none() {
        return is_mate(board);
    }
    answers.all(|after| can_mate(&after))
}
