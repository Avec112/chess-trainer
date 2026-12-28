//! Turning Points: the moves in the player's own games that left them a much
//! lower chance of winning than the best move, as an Engine judges it. The
//! Trainer never starts the Engine. It is given a `Judge`.

use cozy_chess::{Board, GameStatus, util};
use serde::Serialize;

use crate::{Game, PlayedMove, exercise::describe, position::play_uci, tactics};

/// How many points lower the chance of winning must be after the player's move
/// than after the best one. Lichess draws the same line.
const THRESHOLD: f64 = 15.0;
/// How far under that line a quick judgement may be for a careful one to follow.
const QUICK_MARGIN: f64 = 5.0;
/// How far under their chance before the opponent's last move the player may
/// be after their own, for a chance to be missed.
const MISSED_MARGIN: f64 = 5.0;
/// One move is clearly best when the second best is more than this many points
/// behind, as when Lichess makes its puzzles.
const EXERCISE_MARGIN: f64 = 35.0;
/// How many positions the Engine may search. To be tuned when it is measured.
const QUICK_NODES: u32 = 150_000;
const CAREFUL_NODES: u32 = 1_500_000;
/// How many pawns further ahead a side must be after taking a piece, for it to
/// be what was there.
const PAWNS_FOR_A_PIECE: i32 = 2;

/// How an Engine values a position, for the side to move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Score {
    /// How far ahead, in hundredths of a pawn.
    Pawns(i32),
    /// The moves until mate. Negative when the side to move is the one mated.
    Mate(i32),
}

impl Score {
    /// The chance of winning for the side to move, from 0 to 100, by the
    /// formula Lichess uses. More than ten pawns ahead makes no difference.
    pub fn chance(self) -> f64 {
        match self {
            Self::Pawns(hundredths) => {
                let hundredths = f64::from(hundredths.clamp(-1000, 1000));
                100.0 / (1.0 + (-0.00368208 * hundredths).exp())
            }
            Self::Mate(moves) if moves > 0 => 100.0,
            Self::Mate(_) => 0.0,
        }
    }
}

/// A line the Engine expects, and how it values the position by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgedLine {
    pub score: Score,
    /// Written as `e2e4`, and `e1g1` for castling.
    pub moves: Vec<String>,
}

/// How much work the Engine puts into a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Care {
    Quick,
    Careful,
}

impl Care {
    /// How many positions the Engine may search.
    pub fn nodes(self) -> u32 {
        match self {
            Self::Quick => QUICK_NODES,
            Self::Careful => CAREFUL_NODES,
        }
    }

    /// How many of its best lines the Engine must return.
    pub fn lines(self) -> u32 {
        match self {
            Self::Quick => 1,
            Self::Careful => 2,
        }
    }
}

/// The player cancelled, or the Engine failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stopped;

/// Something that judges positions, such as the Engine.
pub trait Judge {
    /// The best lines in a position in FEN, the best first, as many as `care`
    /// asks for. Fewer if there are fewer legal moves.
    fn judge(&mut self, position: &str, care: Care) -> Result<Vec<JudgedLine>, Stopped>;
}

/// What there was to gain at a Turning Point: for the player when a chance was
/// missed, and for the opponent when the move cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Gain {
    MateInOne,
    MateInTwo,
    Fork,
    Pin,
    Skewer,
    DiscoveredAttack,
    /// A piece or a pawn that could be taken.
    Piece,
}

impl Gain {
    const ALL: [Self; 7] = [
        Self::MateInOne,
        Self::MateInTwo,
        Self::Fork,
        Self::Pin,
        Self::Skewer,
        Self::DiscoveredAttack,
        Self::Piece,
    ];

    /// The name it is stored under, the same as in the UI. Those that are
    /// Motifs too have the name of the Motif.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::MateInOne => "mate-in-one",
            Self::MateInTwo => "mate-in-two",
            Self::Fork => "fork",
            Self::Pin => "pin",
            Self::Skewer => "skewer",
            Self::DiscoveredAttack => "discovered-attack",
            Self::Piece => "piece",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|gain| gain.name() == name)
    }
}

/// What the player finds in an Exercise made from a Turning Point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExerciseKind {
    /// The best move, in place of the one they played.
    Better,
    /// The opponent's best answer to the move they played.
    Answer,
}

/// A move by the player that left them a much lower chance of winning than the
/// best move. Moves are written as `e2e4`, and `e1g1` for castling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurningPoint {
    /// As players number moves.
    pub move_number: u32,
    /// The position before the opponent's last move, in FEN. The one before the
    /// player's move if that is the first of the game.
    pub start: String,
    /// The opponent's last move. `None` before the first move of the game.
    pub opponent_move: Option<String>,
    /// The move the player played.
    pub played: String,
    /// What the Engine expects from the position before the player's move. It
    /// starts with the best move, and is never empty.
    pub best_line: Vec<String>,
    /// What the Engine expects after the move the player played. It starts with
    /// the opponent's best answer. Empty if the move ended the game.
    pub answer_line: Vec<String>,
    /// The player's chance of winning with the best move, from 0 to 100.
    pub chance_before: i32,
    /// The same after the move they played.
    pub chance_after: i32,
    /// Whether it is a chance the opponent gave and the player did not take.
    /// If not, the move cost something.
    pub missed: bool,
    /// `None` when the rules of chess cannot tell what was there.
    pub gain: Option<Gain>,
    /// `None` when no move is clearly best.
    pub exercise: Option<ExerciseKind>,
}

/// What a `Judge` says about a position where the game goes on.
struct Judgement {
    /// The best line, as far as its moves are legal. Never empty.
    line: Vec<String>,
    score: Score,
    /// For the side to move.
    chance: f64,
    /// Whether the best move is clearly best. Never in a quick judgement, which
    /// has one line.
    is_clear: bool,
}

fn ask(judge: &mut dyn Judge, board: &Board, care: Care) -> Result<Judgement, Stopped> {
    let lines = judge.judge(&board.to_string(), care)?;
    let best = lines.first().ok_or(Stopped)?;
    // The Engine is another program, so what it says is checked.
    let legal = follow(board, &best.moves).len();
    if legal == 0 {
        return Err(Stopped);
    }
    let chance = best.score.chance();
    let second = lines.get(1).map(|second| second.score.chance());
    Ok(Judgement {
        line: best.moves[..legal].to_vec(),
        score: best.score,
        chance,
        is_clear: second.is_some_and(|second| chance - second > EXERCISE_MARGIN),
    })
}

/// Each move of a line with the position after it, as far as the moves are legal.
fn follow(board: &Board, line: &[String]) -> Vec<(PlayedMove, Board)> {
    let followed = line.iter().scan(board.clone(), |board, uci| {
        let (played, after) = play_uci(board, uci)?;
        let played = describe(board, played);
        *board = after.clone();
        Some((played, after))
    });
    followed.collect()
}

/// The chance of winning for the side to move where the rules have ended the
/// game, which the Engine is not asked about. `None` while it goes on.
fn chance_at_end(board: &Board) -> Option<f64> {
    match board.status() {
        GameStatus::Ongoing => None,
        GameStatus::Drawn => Some(50.0),
        GameStatus::Won => Some(0.0),
    }
}

/// What a line gains for the side to move, when the rules of chess can tell.
fn gain(board: &Board, judged: &Judgement) -> Option<Gain> {
    match judged.score {
        Score::Mate(1) => return Some(Gain::MateInOne),
        Score::Mate(2) => return Some(Gain::MateInTwo),
        _ => {}
    }
    let line = &judged.line[..judged.line.len().min(3)];
    let tactic = tactics::find(board, &line.join(" "));
    let takes_piece = || {
        let after = follow(board, line);
        let ((_, first), (_, last)) = (after.first()?, after.last()?);
        let side = board.side_to_move();
        let takes = first.colors(!side).len() < board.colors(!side).len();
        let gained = tactics::ahead(last, side) - tactics::ahead(board, side);
        (takes && gained >= PAWNS_FOR_A_PIECE).then_some(Gain::Piece)
    };
    tactic
        .and_then(|motif| Gain::from_name(motif.name()))
        .or_else(takes_piece)
}

/// The Turning Points in a game, in the order they came. A move that cannot be
/// read ends the game there.
pub fn turning_points(game: &Game, judge: &mut dyn Judge) -> Result<Vec<TurningPoint>, Stopped> {
    let mut boards = vec![Board::default()];
    let mut moves = vec![];
    for san in game.moves.split_whitespace() {
        let board = &boards[boards.len() - 1];
        let Ok(played) = util::parse_san_move(board, san) else {
            break;
        };
        moves.push(util::display_uci_move(board, played).to_string());
        let mut after = board.clone();
        after.play(played);
        boards.push(after);
    }
    // The player's chance in each position, and the move a quick judgement
    // prefers there.
    let mut quick = vec![];
    for board in &boards {
        let (chance, best) = match chance_at_end(board) {
            Some(chance) => (chance, None),
            None => {
                let mut judged = ask(judge, board, Care::Quick)?;
                (judged.chance, Some(judged.line.swap_remove(0)))
            }
        };
        let is_players = game.side.is_to_move(board);
        quick.push((if is_players { chance } else { 100.0 - chance }, best));
    }

    let mut found = vec![];
    for (ply, played) in moves.iter().enumerate() {
        let (board, after) = (&boards[ply], &boards[ply + 1]);
        let (chance, best) = &quick[ply];
        let looks_like_one = game.side.is_to_move(board)
            && best.as_ref().is_some_and(|best| best != played)
            && chance - quick[ply + 1].0 >= THRESHOLD - QUICK_MARGIN;
        if !looks_like_one {
            continue;
        }
        let before = ask(judge, board, Care::Careful)?;
        if before.line[0] == *played {
            continue;
        }
        let (answer, chance_after) = match chance_at_end(after) {
            Some(chance) => (None, 100.0 - chance),
            None => {
                let answer = ask(judge, after, Care::Careful)?;
                let chance = 100.0 - answer.chance;
                (Some(answer), chance)
            }
        };
        if before.chance - chance_after < THRESHOLD {
            continue;
        }
        let earlier = ply.checked_sub(1);
        let missed =
            earlier.is_some_and(|earlier| chance_after >= quick[earlier].0 - MISSED_MARGIN);
        found.push(TurningPoint {
            move_number: ply as u32 / 2 + 1,
            start: boards[earlier.unwrap_or(ply)].to_string(),
            opponent_move: earlier.map(|earlier| moves[earlier].clone()),
            played: played.clone(),
            // What was there shows in the best line when a chance was missed,
            // and in the opponent's answer when the move cost.
            gain: if missed {
                gain(board, &before)
            } else {
                answer.as_ref().and_then(|answer| gain(after, answer))
            },
            exercise: match &answer {
                Some(answer) if !missed && answer.is_clear => Some(ExerciseKind::Answer),
                _ if before.is_clear => Some(ExerciseKind::Better),
                _ => None,
            },
            chance_before: before.chance.round() as i32,
            chance_after: chance_after.round() as i32,
            missed,
            best_line: before.line,
            answer_line: answer.map(|answer| answer.line).unwrap_or_default(),
        });
    }
    Ok(found)
}
