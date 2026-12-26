//! Exercises: positions from outside the Openings, where the rules of chess
//! tell whether a move is right.

use cozy_chess::{Board, Color, GameStatus, Move, Piece, util};
use serde::{Deserialize, Serialize};

use crate::{
    ContentError, Level, MoveOutcome, PlayedMove, Position, Progress, Side, SquareMove, Turn,
    position::legal_moves,
    round::Round,
    session::{WRONG_MOVES_BEFORE_ARROW, WRONG_MOVES_BEFORE_HIGHLIGHT},
};

/// What an Exercise trains.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Motif {
    MateInOne,
    MateInTwo,
}

impl Motif {
    pub const ALL: [Self; 2] = [Self::MateInOne, Self::MateInTwo];

    /// The name it is stored under, the same as in files and in the UI.
    pub fn name(self) -> &'static str {
        match self {
            Self::MateInOne => "mate-in-one",
            Self::MateInTwo => "mate-in-two",
        }
    }

    /// How many moves an Exercise has: the opponent's last one and the solution.
    fn move_count(self) -> usize {
        match self {
            Self::MateInOne => 2,
            Self::MateInTwo => 4,
        }
    }
}

/// A content file with the Exercises for one Motif at one Level.
#[derive(Clone, Copy)]
pub struct ExerciseFile<'a> {
    pub motif: Motif,
    pub level: Level,
    /// `id,fen,moves` in each row. The first move is the opponent's last one,
    /// played from the position, and the rest are the solution.
    pub rows: &'a str,
}

#[derive(Clone)]
pub(crate) struct Exercise {
    /// Not unique among Motifs.
    pub(crate) id: String,
    pub(crate) motif: Motif,
    /// The position before the first of `moves`.
    start: Board,
    moves: Vec<Move>,
}

/// The Exercises for one Motif at one Level.
pub(crate) struct ExerciseSet {
    pub(crate) motif: Motif,
    pub(crate) level: Level,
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
            exercises: file.rows.lines().map(read_row).collect::<Result<_, _>>()?,
        })
    }
}

impl Exercise {
    fn read(motif: Motif, id: &str, fen: &str, moves: &str) -> Result<Self, ContentError> {
        let invalid = || ContentError::InvalidExercise { id: id.to_owned() };
        let start = Board::from_fen(fen, false).map_err(|_| invalid())?;
        let mut board = start.clone();
        let mut played = vec![];
        for uci in moves.split(' ') {
            let next = util::parse_uci_move(&board, uci).map_err(|_| invalid())?;
            board.try_play(next).map_err(|_| invalid())?;
            played.push(next);
        }
        if played.len() != motif.move_count() || board.status() != GameStatus::Won {
            return Err(invalid());
        }
        Ok(Self {
            id: id.to_owned(),
            motif,
            start,
            moves: played,
        })
    }

    fn side(&self) -> Side {
        match self.start.side_to_move() {
            Color::White => Side::Black,
            Color::Black => Side::White,
        }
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
    /// One for each move of the solution, the opponent's replies included.
    pub steps: Vec<ExampleStep>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExampleStep {
    pub position: Position,
    /// The next move of the solution, with an explanation.
    pub next_move: PlayedMove,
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
    /// One for each move of the solution.
    explanations: Vec<String>,
}

pub(crate) fn read_examples(file: &str) -> Result<Vec<Example>, ContentError> {
    let file: ExampleFile = toml::from_str(file)?;
    let read = |entry: ExampleEntry| {
        let exercise = Exercise::read(entry.motif, &entry.name, &entry.fen, &entry.moves)?;
        let solution = &exercise.moves[1..];
        if entry.explanations.len() != solution.len() {
            return Err(ContentError::UnexplainedExample { name: entry.name });
        }
        let (mut board, mut position) = play(&exercise.start, exercise.moves[0]);
        let mut steps = vec![];
        for (&next, explanation) in solution.iter().zip(entry.explanations) {
            let next_move = PlayedMove {
                explanation,
                ..describe(&board, next)
            };
            let (board_after, position_after) = play(&board, next);
            steps.push(ExampleStep {
                position,
                next_move,
            });
            (board, position) = (board_after, position_after);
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

/// What the page with Exercises tells about a Motif at the player's Level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MotifSummary {
    pub motif: Motif,
    pub total: usize,
    /// How many were right on the first try the last time they were asked.
    pub solved: usize,
    /// Whether the player has tried an Exercise with the Motif, at any Level.
    /// If not, the examples come first.
    pub is_started: bool,
}

/// What the UI shows at one point in a session with Exercises.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseView {
    pub motif: Motif,
    pub side: Side,
    pub position: Position,
    pub turn: Turn,
    /// The move the arrow points out. `None` until the player has made enough
    /// Wrong Moves.
    pub next_move: Option<PlayedMove>,
    /// The square of the piece to move, as a hint.
    pub highlight: Option<String>,
    /// Empty unless it is the player's turn.
    pub legal_moves: Vec<SquareMove>,
    /// In the whole Exercise.
    pub wrong_moves: u32,
    /// How many moves the player has left to find.
    pub moves_left: usize,
    pub progress: Progress,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExerciseResult {
    pub outcome: MoveOutcome,
    pub exercise: ExerciseView,
}

/// The player's way through the Exercises in a session.
pub(crate) struct ExerciseSession {
    pub(crate) round: Round<Exercise>,
    board: Board,
    position: Position,
    /// How many of the Exercise's moves have been played. All after a mate.
    step: usize,
    pub(crate) wrong_moves: u32,
    /// Since the last right move. The hints follow these.
    wrong_moves_here: u32,
}

impl ExerciseSession {
    pub(crate) fn new(round: Round<Exercise>) -> Self {
        let exercise = &round.current;
        let (board, position) = play(&exercise.start, exercise.moves[0]);
        Self {
            round,
            board,
            position,
            step: 1,
            wrong_moves: 0,
            wrong_moves_here: 0,
        }
    }

    pub(crate) fn turn(&self) -> Turn {
        if self.step == self.round.current.moves.len() {
            Turn::Complete
        } else if self.step % 2 == 1 {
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
                .then(|| describe(&self.board, exercise.moves[self.step]))
        };
        let legal_moves = match turn {
            Turn::Player => legal_moves(&self.board),
            Turn::Opponent | Turn::Complete => vec![],
        };
        ExerciseView {
            motif: exercise.motif,
            side: exercise.side(),
            position: self.position.clone(),
            turn,
            next_move: hint(WRONG_MOVES_BEFORE_ARROW),
            highlight: hint(WRONG_MOVES_BEFORE_HIGHLIGHT).map(|solution| solution.from),
            legal_moves: legal_moves
                .into_iter()
                .map(|(squares, _)| squares)
                .collect(),
            wrong_moves: self.wrong_moves,
            moves_left: (exercise.moves.len() - self.step).div_ceil(2),
            progress: self.round.progress(turn == Turn::Complete),
        }
    }

    /// Plays a move for the player. Every move that mates is right. Before the
    /// last move, so is the stored one.
    pub(crate) fn play(&mut self, from: &str, to: &str) -> MoveOutcome {
        if self.turn() != Turn::Player {
            return MoveOutcome::Illegal;
        }
        let legal = legal_moves(&self.board);
        let Some((_, played)) = legal
            .into_iter()
            .find(|(squares, _)| squares.from == from && squares.to == to)
        else {
            return MoveOutcome::Illegal;
        };
        // The player cannot choose the new piece, so they get one that mates.
        let pieces = [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight];
        let mate = pieces
            .map(|piece| play(&self.board, with_promotion(played, piece)))
            .into_iter()
            .find(|(board, _)| board.status() == GameStatus::Won);
        if let Some((board, position)) = mate {
            self.board = board;
            self.position = position;
            self.step = self.round.current.moves.len();
            self.round.complete(self.wrong_moves);
            return MoveOutcome::Correct;
        }
        // A stored last move mates, so this one comes before it.
        let stored = self.round.current.moves[self.step];
        if (played.from, played.to) == (stored.from, stored.to) {
            self.play_stored();
            self.wrong_moves_here = 0;
            return MoveOutcome::Correct;
        }
        self.wrong_moves += 1;
        self.wrong_moves_here += 1;
        MoveOutcome::WrongMove {
            attempted: play(&self.board, played).1,
            other_openings: vec![],
        }
    }

    /// Plays the opponent's reply. Does nothing unless it is their turn.
    pub(crate) fn play_reply(&mut self) {
        if self.turn() == Turn::Opponent {
            self.play_stored();
        }
    }

    fn play_stored(&mut self) {
        let stored = self.round.current.moves[self.step];
        (self.board, self.position) = play(&self.board, stored);
        self.step += 1;
    }
}

/// The same move, to another piece if it is a promotion.
fn with_promotion(played: Move, piece: Piece) -> Move {
    Move {
        promotion: played.promotion.map(|_| piece),
        ..played
    }
}

fn describe(board: &Board, played: Move) -> PlayedMove {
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
