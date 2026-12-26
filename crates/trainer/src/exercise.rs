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
}

impl Motif {
    pub const ALL: [Self; 1] = [Self::MateInOne];

    /// The name it is stored under, the same as in files and in the UI.
    pub fn name(self) -> &'static str {
        match self {
            Self::MateInOne => "mate-in-one",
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
        // The opponent's last move and the mate.
        if played.len() != 2 || board.status() != GameStatus::Won {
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

    /// The move the hints point out, when the player is to move on `board`.
    fn solution(&self, board: &Board) -> PlayedMove {
        describe(board, self.moves[1])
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
    pub position: Position,
    /// The solution, with an explanation.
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
    explanation: String,
}

pub(crate) fn read_examples(file: &str) -> Result<Vec<Example>, ContentError> {
    let file: ExampleFile = toml::from_str(file)?;
    let read = |entry: ExampleEntry| {
        let exercise = Exercise::read(entry.motif, &entry.name, &entry.fen, &entry.moves)?;
        let (board, position) = play(&exercise.start, exercise.moves[0]);
        Ok(Example {
            motif: entry.motif,
            name: entry.name,
            side: exercise.side(),
            position,
            next_move: PlayedMove {
                explanation: entry.explanation,
                ..exercise.solution(&board)
            },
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
    pub legal_moves: Vec<SquareMove>,
    pub wrong_moves: u32,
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
    pub(crate) wrong_moves: u32,
}

impl ExerciseSession {
    pub(crate) fn new(round: Round<Exercise>) -> Self {
        let exercise = &round.current;
        let (board, position) = play(&exercise.start, exercise.moves[0]);
        Self {
            round,
            board,
            position,
            wrong_moves: 0,
        }
    }

    pub(crate) fn turn(&self) -> Turn {
        if self.board.status() == GameStatus::Won {
            Turn::Complete
        } else {
            Turn::Player
        }
    }

    pub(crate) fn view(&self) -> ExerciseView {
        let turn = self.turn();
        let exercise = &self.round.current;
        let hint = |wrong_moves| {
            (turn == Turn::Player && self.wrong_moves >= wrong_moves)
                .then(|| exercise.solution(&self.board))
        };
        ExerciseView {
            motif: exercise.motif,
            side: exercise.side(),
            position: self.position.clone(),
            turn,
            next_move: hint(WRONG_MOVES_BEFORE_ARROW),
            highlight: hint(WRONG_MOVES_BEFORE_HIGHLIGHT).map(|solution| solution.from),
            // None after mate.
            legal_moves: legal_moves(&self.board)
                .into_iter()
                .map(|(squares, _)| squares)
                .collect(),
            wrong_moves: self.wrong_moves,
            progress: self.round.progress(turn == Turn::Complete),
        }
    }

    /// Plays a move for the player. Every move that mates is right.
    pub(crate) fn play(&mut self, from: &str, to: &str) -> MoveOutcome {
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
            self.round.complete(self.wrong_moves);
            return MoveOutcome::Correct;
        }
        self.wrong_moves += 1;
        MoveOutcome::WrongMove {
            attempted: play(&self.board, played).1,
            other_openings: vec![],
        }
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
