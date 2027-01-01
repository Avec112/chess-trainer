//! Exercises: positions from outside the Openings, with a stored solution. Any
//! mate is right too.

use cozy_chess::{Board, GameStatus, Move, Piece, util};
use jiff::civil::Date;
use serde::{Deserialize, Serialize};

use crate::{
    ContentError, ExerciseKind, Level, MoveOutcome, NextPack, PlayedMove, Position, Progress, Side,
    SquareMove, Turn,
    play_on::play_on_from,
    position::{legal_moves, play_uci},
    round::{LastTry, MOST_TASKS, Round},
    schedule::{Schedule, is_due},
    session::{WRONG_MOVES_BEFORE_ARROW, WRONG_MOVES_BEFORE_HIGHLIGHT},
};

/// What an Exercise trains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Motif {
    MateInOne,
    MateInTwo,
    DefendAgainstMate,
    Fork,
    Pin,
    Skewer,
    DiscoveredAttack,
    /// The player's own Turning Points. It has no Packs, no examples and no
    /// Level.
    YourGames,
}

impl Motif {
    pub const ALL: [Self; 8] = [
        Self::MateInOne,
        Self::MateInTwo,
        Self::DefendAgainstMate,
        Self::Fork,
        Self::Pin,
        Self::Skewer,
        Self::DiscoveredAttack,
        Self::YourGames,
    ];

    /// The name it is stored under, the same as in files and in the UI.
    pub fn name(self) -> &'static str {
        match self {
            Self::MateInOne => "mate-in-one",
            Self::MateInTwo => "mate-in-two",
            Self::DefendAgainstMate => "defend-against-mate",
            Self::Fork => "fork",
            Self::Pin => "pin",
            Self::Skewer => "skewer",
            Self::DiscoveredAttack => "discovered-attack",
            Self::YourGames => "your-games",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|motif| motif.name() == name)
    }

    /// How many moves the player finds in an Exercise.
    pub(crate) fn moves_to_find(self) -> usize {
        self.solution_length().div_ceil(2)
    }

    /// How many moves the solution has, the opponent's reply included.
    fn solution_length(self) -> usize {
        match self {
            Self::MateInOne | Self::DefendAgainstMate | Self::YourGames => 1,
            Self::MateInTwo | Self::Fork | Self::Pin | Self::Skewer | Self::DiscoveredAttack => 3,
        }
    }
}

/// A content file with the Exercises for one Motif at one Level.
#[derive(Clone, Copy)]
pub struct ExerciseFile<'a> {
    pub motif: Motif,
    pub level: Level,
    /// `id,fen,moves` in each row. The first move is the opponent's last one,
    /// played from the position, and the rest are the solution. When defending
    /// against mate, the opponent's move may be missing.
    pub rows: &'a str,
}

#[derive(Clone)]
pub(crate) struct Exercise {
    /// Not unique among Motifs.
    pub(crate) id: String,
    pub(crate) motif: Motif,
    /// The position the player gets.
    start: Board,
    /// The opponent's move that led to `start`, if it is known.
    last_move: Option<PlayedMove>,
    /// The player's moves, with the opponent's replies between them.
    solution: Vec<Move>,
    /// `None` unless it is made from one of the player's own games.
    in_game: Option<PlayedInGame>,
}

/// What happened in the player's own game, where an Exercise is made from it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayedInGame {
    pub kind: ExerciseKind,
    /// The Side the player had in the game.
    pub side: Side,
    /// The move the player played, in standard notation.
    pub san: String,
    /// As players number moves.
    pub move_number: u32,
    /// The day the game ended where the player is, such as `2026-12-27`.
    pub day: String,
    /// The Turning Point it is made from, as `explore_turning_point` takes it.
    pub turning_point: i64,
    /// The moves from the position of the Turning Point to where the Exercise
    /// starts, written as `e2e4`. With the move that solves it, they are where
    /// the player goes on from.
    pub before: Vec<String>,
}

/// The Exercises for one Motif at one Level.
pub(crate) struct ExerciseSet {
    pub(crate) motif: Motif,
    pub(crate) level: Level,
    /// The name of the Pack they came in. `None` for those that ship in the app.
    pub(crate) pack: Option<String>,
    pub(crate) exercises: Vec<Exercise>,
}

impl ExerciseSet {
    pub(crate) fn read(file: &ExerciseFile) -> Result<Self, ContentError> {
        let read_row = |row: &str| {
            let mut fields = row.splitn(3, ',');
            let mut field = || fields.next().unwrap_or_default();
            Exercise::read(file.motif, field(), field(), field())
        };
        Ok(Self {
            motif: file.motif,
            level: file.level,
            pack: None,
            exercises: file.rows.lines().map(read_row).collect::<Result<_, _>>()?,
        })
    }
}

impl Exercise {
    fn read(motif: Motif, id: &str, fen: &str, moves: &str) -> Result<Self, ContentError> {
        let invalid = || ContentError::InvalidExercise { id: id.to_owned() };
        let mut start = Board::from_fen(fen, false).map_err(|_| invalid())?;
        let mut last_move = None;
        let mut moves: Vec<_> = moves.split(' ').collect();
        let has_last_move = moves.len() == motif.solution_length() + 1;
        if has_last_move {
            let played = util::parse_uci_move(&start, moves.remove(0)).map_err(|_| invalid())?;
            let before = start.clone();
            start.try_play(played).map_err(|_| invalid())?;
            last_move = Some(describe(&before, played));
        }
        let mut board = start.clone();
        let mut solution = vec![];
        let mut takes_piece = false;
        for uci in moves {
            let next = util::parse_uci_move(&board, uci).map_err(|_| invalid())?;
            takes_piece = board.color_on(next.to) == Some(!board.side_to_move())
                && board.piece_on(next.to) != Some(Piece::Pawn);
            board.try_play(next).map_err(|_| invalid())?;
            solution.push(next);
        }
        let is_solved = match motif {
            Motif::MateInOne | Motif::MateInTwo => {
                has_last_move && board.status() == GameStatus::Won
            }
            Motif::DefendAgainstMate => threat(&start).is_some() && find_mate(&board).is_none(),
            // Whether the moves are good was judged by an engine when the packs were made.
            Motif::Fork | Motif::Pin | Motif::Skewer | Motif::DiscoveredAttack => {
                has_last_move && takes_piece
            }
            // No file has them. They are made from the player's own games.
            Motif::YourGames => false,
        };
        if solution.len() != motif.solution_length() || !is_solved {
            return Err(invalid());
        }
        Ok(Self {
            id: id.to_owned(),
            motif,
            start,
            last_move,
            solution,
            in_game: None,
        })
    }

    /// An Exercise from one of the player's own games. `moves` are played from
    /// the position, written as `e2e4`. The last is the one to find, and the
    /// one before it is shown as the last move. `None` if they are not legal.
    pub(crate) fn from_game(
        id: String,
        fen: &str,
        moves: &[&str],
        in_game: PlayedInGame,
    ) -> Option<Self> {
        let mut start = Board::from_fen(fen, false).ok()?;
        let (solution, before) = moves.split_last()?;
        let mut last_move = None;
        for uci in before {
            let (played, after) = play_uci(&start, uci)?;
            last_move = Some(describe(&start, played));
            start = after;
        }
        let (solution, _) = play_uci(&start, solution)?;
        Some(Self {
            id,
            motif: Motif::YourGames,
            start,
            last_move,
            solution: vec![solution],
            in_game: Some(in_game),
        })
    }

    fn side(&self) -> Side {
        Side::to_move(&self.start)
    }

    fn position(&self) -> Position {
        Position::new(&self.start, self.last_move.clone())
    }
}

/// A solved Exercise that shows the player how a Motif works.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Example {
    #[serde(skip)]
    pub(crate) motif: Motif,
    pub name: String,
    pub side: Side,
    /// The opponent's threat, if the Motif is about one, and then one for each
    /// move of the solution, the opponent's replies included.
    pub steps: Vec<ExampleStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExampleStep {
    pub position: Position,
    pub kind: StepKind,
    /// The move to point out, with an explanation.
    pub next_move: PlayedMove,
}

/// Whose move a step of an Example points out.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum StepKind {
    Player,
    Opponent,
    /// A mate by the opponent that the player has to stop. It is not played.
    Threat,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExampleFile {
    examples: Vec<ExampleEntry>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ExampleEntry {
    motif: Motif,
    name: String,
    fen: String,
    moves: String,
    /// One for each step.
    explanations: Vec<String>,
}

pub(crate) fn read_examples(file: &str) -> Result<Vec<Example>, ContentError> {
    let file: ExampleFile = toml::from_str(file)?;
    let read = |entry: ExampleEntry| {
        let exercise = Exercise::read(entry.motif, &entry.name, &entry.fen, &entry.moves)?;
        let mut board = exercise.start.clone();
        let mut position = exercise.position();
        let mut steps = vec![];
        if entry.motif == Motif::DefendAgainstMate {
            steps.extend(threat(&board).map(|next_move| ExampleStep {
                position: position.clone(),
                kind: StepKind::Threat,
                next_move,
            }));
        }
        let kinds = [StepKind::Player, StepKind::Opponent].into_iter().cycle();
        for (&next, kind) in exercise.solution.iter().zip(kinds) {
            let next_move = describe(&board, next);
            let (board_after, position_after) = play(&board, next);
            steps.push(ExampleStep {
                position,
                kind,
                next_move,
            });
            (board, position) = (board_after, position_after);
        }
        if entry.explanations.len() != steps.len() {
            return Err(ContentError::UnexplainedExample { name: entry.name });
        }
        for (step, explanation) in steps.iter_mut().zip(entry.explanations) {
            step.next_move.explanation = explanation;
        }
        Ok(Example {
            motif: entry.motif,
            name: entry.name,
            side: exercise.side(),
            steps,
        })
    };
    file.examples.into_iter().map(read).collect()
}

/// The days a missed Exercise waits before it returns for the last time.
const LAST_INTERVAL: i32 = 7;

/// What the player's tries at an Exercise have led to.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Standing {
    tried_on: Date,
    /// When it returns after a miss. `None` when it is done.
    returns: Option<Schedule>,
}

impl Standing {
    pub(crate) fn after(before: Option<Self>, last_try: LastTry) -> Self {
        let tried_on = last_try.tried_on;
        let returns = before.and_then(|standing| standing.returns);
        Self {
            tried_on,
            returns: if last_try.is_right {
                returns
                    .filter(|returns| {
                        returns.interval_days < LAST_INTERVAL
                            || !is_due(returns.days_left(tried_on))
                    })
                    .map(|returns| returns.after_flawless_practice(tried_on))
            } else {
                Some(Schedule::first(tried_on))
            },
        }
    }

    pub(crate) fn is_done(&self) -> bool {
        self.returns.is_none()
    }

    /// The days until it returns. `None` when it is done.
    pub(crate) fn days_left(&self, today: Date) -> Option<i32> {
        self.returns.map(|returns| returns.days_left(today))
    }

    /// Whether it was missed and has returned.
    pub(crate) fn is_due(&self, today: Date) -> bool {
        self.days_left(today).is_some_and(is_due)
    }
}

/// Exercises with one Motif to choose from.
pub(crate) type Candidates = Vec<(Exercise, Option<Standing>)>;

/// The Exercises for one session, in order, from those of each Motif. Those Due
/// come first. Then the Motifs take turns, each with those never tried before
/// those done longest ago. Exercises that wait to return are left out.
pub(crate) fn choose(
    motifs: Vec<Candidates>,
    today: Date,
    random: &mut fastrand::Rng,
) -> Vec<Exercise> {
    let mut found = vec![];
    for mut exercises in motifs {
        // Sorting keeps the random order of those that are equal.
        random.shuffle(&mut exercises);
        exercises.sort_by_key(|(_, standing)| standing.map(|standing| standing.tried_on));
        let (mut due, mut others) = (0.., 0..);
        for (exercise, standing) in exercises {
            let place = match standing.and_then(|standing| standing.days_left(today)) {
                None => (1, others.next()),
                Some(days_left) if is_due(days_left) => (0, due.next()),
                Some(_) => continue,
            };
            found.push((place, exercise));
        }
    }
    // The Motifs must not take turns in the same order each time.
    random.shuffle(&mut found);
    found.sort_by_key(|&(place, _)| place);
    found.truncate(MOST_TASKS);
    found.into_iter().map(|(_, exercise)| exercise).collect()
}

/// What the page with Exercises shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExercisesScreen {
    pub motifs: Vec<MotifSummary>,
    /// Whether several Motifs are started, so that they can be mixed, and one of
    /// them has something to ask today.
    pub mixed_exercises: bool,
    /// How long the player has to wait before fetching a Pack.
    pub fetch_opens_in_minutes: Option<u32>,
}

/// What the page with Exercises tells about a Motif at the player's Level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MotifSummary {
    pub motif: Motif,
    pub total: usize,
    /// How many of them came in Packs.
    pub fetched: usize,
    /// `None` when all are fetched.
    pub next_pack: Option<NextPack>,
    /// How many are done: right on the first try, or each time they returned
    /// after a miss.
    pub solved: usize,
    /// How many were missed and have returned.
    pub due: usize,
    /// The days until an Exercise returns, when there is nothing to ask today.
    pub returns_in_days: Option<i32>,
    /// Whether the player has tried an Exercise with the Motif, at any Level.
    /// If not, the examples come first.
    pub is_started: bool,
}

/// What the UI shows at one point in a session with Exercises.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseView {
    /// `None` while it is secret, in a session that mixes Motifs.
    pub motif: Option<Motif>,
    pub side: Side,
    pub position: Position,
    pub turn: Turn,
    /// The move the arrow points out. `None` until the player has made enough
    /// Wrong Moves, or asks for it.
    pub next_move: Option<PlayedMove>,
    /// The square of the piece to move, as a hint.
    pub highlight: Option<String>,
    /// Empty unless it is the player's turn.
    pub legal_moves: Vec<SquareMove>,
    /// The position in FEN, as `play_on` takes it, for the player who goes on
    /// from it. `None` until the Exercise is complete, and if the game is over.
    pub play_on_from: Option<String>,
    /// In the whole Exercise.
    pub wrong_moves: u32,
    /// How many moves the player has left to find.
    pub moves_left: usize,
    pub progress: Progress,
    /// What happened in the player's own game, if the Exercise is made from
    /// one. `None` while the Motif is secret.
    pub in_game: Option<PlayedInGame>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseResult {
    pub outcome: MoveOutcome,
    /// The position after the opponent's mate, if a Wrong Move did not stop it.
    pub allowed_mate: Option<Position>,
    pub exercise: ExerciseView,
}

/// The player's way through the Exercises in a session.
pub(crate) struct ExerciseSession {
    pub(crate) round: Round<Exercise>,
    board: Board,
    position: Position,
    /// How many moves of the solution have been played. All after a mate.
    step: usize,
    pub(crate) wrong_moves: u32,
    /// Since the last right move. The hints follow these.
    wrong_moves_here: u32,
}

impl ExerciseSession {
    pub(crate) fn new(round: Round<Exercise>) -> Self {
        Self {
            board: round.current.start.clone(),
            position: round.current.position(),
            round,
            step: 0,
            wrong_moves: 0,
            wrong_moves_here: 0,
        }
    }

    pub(crate) fn turn(&self) -> Turn {
        if self.step == self.round.current.solution.len() {
            Turn::Complete
        } else if self.step.is_multiple_of(2) {
            Turn::Player
        } else {
            Turn::Opponent
        }
    }

    pub(crate) fn view(&self) -> ExerciseView {
        let turn = self.turn();
        let exercise = &self.round.current;
        let hint = |wrong_moves| {
            (turn == Turn::Player && self.wrong_moves_here >= wrong_moves)
                .then(|| describe(&self.board, exercise.solution[self.step]))
        };
        let legal_moves = match turn {
            Turn::Player => legal_moves(&self.board),
            Turn::Opponent | Turn::Complete => vec![],
        };
        let progress = self.round.progress(turn == Turn::Complete);
        ExerciseView {
            motif: (!progress.origin_is_secret).then_some(exercise.motif),
            side: exercise.side(),
            position: self.position.clone(),
            turn,
            next_move: hint(WRONG_MOVES_BEFORE_ARROW),
            highlight: hint(WRONG_MOVES_BEFORE_HIGHLIGHT).map(|solution| solution.from),
            legal_moves: legal_moves
                .into_iter()
                .map(|(squares, _)| squares)
                .collect(),
            play_on_from: (turn == Turn::Complete)
                .then(|| play_on_from(&self.board))
                .flatten(),
            wrong_moves: self.wrong_moves,
            moves_left: (exercise.solution.len() - self.step).div_ceil(2),
            in_game: exercise
                .in_game
                .clone()
                .filter(|_| !progress.origin_is_secret),
            progress,
        }
    }

    /// Plays a move for the player. Every move that mates is right, and so is
    /// the stored one. Returns also the mate that a Wrong Move did not stop.
    pub(crate) fn play(&mut self, from: &str, to: &str) -> (MoveOutcome, Option<Position>) {
        if self.turn() != Turn::Player {
            return (MoveOutcome::Illegal, None);
        }
        let legal = legal_moves(&self.board);
        let Some((_, played)) = legal
            .into_iter()
            .find(|(squares, _)| squares.from == from && squares.to == to)
        else {
            return (MoveOutcome::Illegal, None);
        };
        let stored = self.round.current.solution[self.step];
        // The player cannot choose the new piece, so they get one that mates.
        if let Some(mate) = as_mate(&self.board, played) {
            (self.board, self.position) = play(&self.board, mate);
            self.step = self.round.current.solution.len();
        } else if (played.from, played.to) == (stored.from, stored.to) {
            self.play_stored();
            self.wrong_moves_here = 0;
        } else {
            self.wrong_moves += 1;
            self.wrong_moves_here += 1;
            let (board, attempted) = play(&self.board, played);
            let allowed_mate = (self.round.current.motif == Motif::DefendAgainstMate)
                .then(|| find_mate(&board))
                .flatten()
                .map(|mate| play(&board, mate).1);
            let outcome = MoveOutcome::WrongMove {
                attempted,
                other_openings: vec![],
            };
            return (outcome, allowed_mate);
        }
        if self.turn() == Turn::Complete {
            self.round.complete(self.wrong_moves);
        }
        (MoveOutcome::Correct, None)
    }

    /// Brings the arrow at once, as a Wrong Move. Says whether it did: not
    /// unless the player is to move and the arrow is not there.
    pub(crate) fn show_move(&mut self) -> bool {
        let shows = self.turn() == Turn::Player && self.wrong_moves_here < WRONG_MOVES_BEFORE_ARROW;
        if shows {
            self.wrong_moves += 1;
            self.wrong_moves_here = WRONG_MOVES_BEFORE_ARROW;
        }
        shows
    }

    /// Plays the opponent's reply. Does nothing unless it is their turn.
    pub(crate) fn play_reply(&mut self) {
        if self.turn() == Turn::Opponent {
            self.play_stored();
        }
    }

    fn play_stored(&mut self) {
        let stored = self.round.current.solution[self.step];
        (self.board, self.position) = play(&self.board, stored);
        self.step += 1;
    }
}

/// The move if it mates, to another piece than a queen if only that mates.
fn as_mate(board: &Board, played: Move) -> Option<Move> {
    let pieces = [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight];
    let mut moves = pieces.into_iter().map(|piece| Move {
        promotion: played.promotion.map(|_| piece),
        ..played
    });
    moves.find(|&played| {
        let mut after = board.clone();
        after.play(played);
        after.status() == GameStatus::Won
    })
}

/// A move that mates at once, for the side to move.
pub(crate) fn find_mate(board: &Board) -> Option<Move> {
    let mut legal = legal_moves(board).into_iter();
    legal.find_map(|(_, played)| as_mate(board, played))
}

/// How the opponent would mate if the player could pass. `None` in check.
fn threat(board: &Board) -> Option<PlayedMove> {
    let passed = board.null_move()?;
    find_mate(&passed).map(|mate| describe(&passed, mate))
}

pub(crate) fn describe(board: &Board, played: Move) -> PlayedMove {
    let san = util::display_san_move(board, played).to_string();
    PlayedMove::new(board, played, san, String::new())
}

/// The position after a legal move.
fn play(board: &Board, played: Move) -> (Board, Position) {
    let last_move = describe(board, played);
    let mut board = board.clone();
    board.play(played);
    let position = Position::new(&board, Some(last_move));
    (board, position)
}
