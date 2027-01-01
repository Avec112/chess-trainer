//! The player's way through one Line, in Learn or in Practice. A session with
//! all Due Lines is a series of these.

use cozy_chess::{Board, util};
use jiff::Timestamp;
use serde::Serialize;

use crate::{
    Line, LineToLearn, Opening, PlayedMove, Position, Side,
    play_on::play_on_from,
    position::{SquareMove, legal_moves},
};

/// What the UI shows at one point in a session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionView {
    pub mode: Mode,
    /// The id of the Opening.
    pub opening: String,
    /// The id of the Line. `None` while it is a secret, in Practice of an
    /// Opening or of all Due Lines, until the Line is complete. Always `None`
    /// for a Snapshot.
    pub line: Option<String>,
    /// The index of `position` in the Line. The starting position is 0.
    pub step: usize,
    pub position: Position,
    pub turn: Turn,
    /// The move the arrow points out. `None` when the Line is complete, and in
    /// Practice until the player has made enough Wrong Moves in the position.
    pub next_move: Option<PlayedMove>,
    /// The square of the piece to move, as a hint in Practice.
    pub highlight: Option<String>,
    /// Empty unless it is the player's turn.
    pub legal_moves: Vec<SquareMove>,
    /// The position in FEN, as `play_on` takes it, for the player who goes on
    /// from it. `None` until the Line is complete, and if the game is over.
    pub play_on_from: Option<String>,
    /// When the Line is complete in Learn: what to learn next in the Opening,
    /// if anything is left.
    pub next_line: Option<LineToLearn>,
    /// Only in a session with Snapshots.
    pub snapshot: Option<Progress>,
    /// Wrong Moves so far in this round of the Line. Always 0 in Learn.
    pub wrong_moves: u32,
    /// When the Line is complete: the days until it is Due. 0 or less if it is
    /// Due already.
    pub returns_in_days: Option<i32>,
    /// In a session with all Due Lines: how many are left after this one,
    /// including Lines that return because of a Wrong Move.
    pub due_lines_left: Option<usize>,
    /// How many of those return because of a Wrong Move.
    pub due_lines_to_repeat: usize,
    /// Whether the completed Line returns later in the same session, because of
    /// a Wrong Move.
    pub returns_this_session: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    Learn,
    Practice,
    /// One move from memory, in a position in the middle of a Line.
    Snapshot,
}

/// How far the player is in a session with Snapshots or Exercises.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    /// Counted from 1. `None` when the task has returned after a Wrong Move.
    pub number: Option<usize>,
    /// How many different tasks the session has.
    pub total: usize,
    /// How many follow after this one, including those that return.
    pub left: usize,
    pub right_first_try: usize,
    /// Whether the player should not be told which Opening or Motif this is,
    /// since they are mixed and the move is not found yet.
    pub origin_is_secret: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Turn {
    Player,
    Opponent,
    Complete,
}

/// How many Wrong Moves in one position it takes to get each hint.
pub(crate) const WRONG_MOVES_BEFORE_HIGHLIGHT: u32 = 2;
pub(crate) const WRONG_MOVES_BEFORE_ARROW: u32 = 3;

/// The most a pause between two moves counts, so that an app left open does not
/// become hours of training. An estimate.
pub(crate) const LONGEST_PAUSE_MILLIS: i64 = 120_000;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveResult {
    pub outcome: MoveOutcome,
    pub session: SessionView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    rename_all = "camelCase",
    rename_all_fields = "camelCase",
    tag = "kind"
)]
pub enum MoveOutcome {
    Correct,
    /// In Learn, a legal move that does not follow the arrow. `attempted` is
    /// the position it led to, so the UI can show it before going back.
    TakenBack {
        attempted: Position,
    },
    /// A Wrong Move in Practice, shown and then taken back in the same way.
    WrongMove {
        attempted: Position,
        /// The names of other Openings where this move is correct in the same
        /// position. Usually empty.
        other_openings: Vec<String>,
    },
    Illegal,
}

pub(crate) struct Session {
    pub(crate) mode: Mode,
    pub(crate) opening_id: String,
    pub(crate) line_id: String,
    /// Whether the player should not know which Line this is.
    line_is_secret: bool,
    side: Side,
    /// Every position from the start to where this session ends the Line.
    positions: Vec<Position>,
    step: usize,
    board: Board,
    pub(crate) wrong_moves: u32,
    wrong_moves_here: u32,
    /// The time spent so far.
    pub(crate) millis: u32,
    /// When that was last added to. `None` before the session has started.
    timed_at: Option<Timestamp>,
}

impl Session {
    /// A session with a Line up to `end`, counted in moves by White and Black.
    pub(crate) fn new(mode: Mode, opening: &Opening, line: &Line, end: usize) -> Self {
        Self {
            mode,
            opening_id: opening.id.clone(),
            line_id: line.id.clone(),
            line_is_secret: false,
            side: opening.side,
            positions: line.path[..=end]
                .iter()
                .map(|&node| opening.tree[node].position.clone())
                .collect(),
            step: 0,
            board: Board::default(),
            wrong_moves: 0,
            wrong_moves_here: 0,
            millis: 0,
            timed_at: None,
        }
    }

    /// Adds the time since the last call, or starts the time the first time.
    pub(crate) fn add_time(&mut self, now: Timestamp) {
        if let Some(before) = self.timed_at.replace(now) {
            // Negative if the clock was set back.
            let pause = now.as_millisecond() - before.as_millisecond();
            self.millis += pause.clamp(0, LONGEST_PAUSE_MILLIS) as u32;
        }
    }

    /// A session with only the move after the first `step` moves of a Line. The
    /// player is to move there.
    pub(crate) fn snapshot(opening: &Opening, line: &Line, step: usize) -> Self {
        let mut session = Self::new(Mode::Snapshot, opening, line, step + 1);
        while session.step < step {
            session.advance();
        }
        session
    }

    /// Keeps the Line from the player until it is complete.
    pub(crate) fn with_secret_line(self) -> Self {
        Self {
            line_is_secret: true,
            ..self
        }
    }

    pub(crate) fn view(&self) -> SessionView {
        let turn = self.turn();
        let next = self.next_move();
        SessionView {
            mode: self.mode,
            opening: self.opening_id.clone(),
            // Several Lines may share a Snapshot, so it does not name one.
            line: (self.mode != Mode::Snapshot && (!self.line_is_secret || turn == Turn::Complete))
                .then(|| self.line_id.clone()),
            step: self.step,
            position: self.positions[self.step].clone(),
            turn,
            next_move: next
                .filter(|_| {
                    self.mode == Mode::Learn || self.wrong_moves_here >= WRONG_MOVES_BEFORE_ARROW
                })
                .cloned(),
            highlight: next
                .filter(|_| self.wrong_moves_here >= WRONG_MOVES_BEFORE_HIGHLIGHT)
                .map(|next| next.from.clone()),
            legal_moves: match turn {
                Turn::Player => legal_moves(&self.board)
                    .into_iter()
                    .map(|(m, _)| m)
                    .collect(),
                Turn::Opponent | Turn::Complete => vec![],
            },
            play_on_from: (turn == Turn::Complete)
                .then(|| play_on_from(&self.board))
                .flatten(),
            next_line: None,
            snapshot: None,
            wrong_moves: self.wrong_moves,
            returns_in_days: None,
            due_lines_left: None,
            due_lines_to_repeat: 0,
            returns_this_session: false,
        }
    }

    /// How many moves by White and Black have been played.
    pub(crate) fn step(&self) -> usize {
        self.step
    }

    pub(crate) fn turn(&self) -> Turn {
        if self.next_move().is_none() {
            Turn::Complete
        } else if self.side.is_to_move(&self.board) {
            Turn::Player
        } else {
            Turn::Opponent
        }
    }

    /// Plays a move for the player. `openings` are all Openings in the register.
    pub(crate) fn play(&mut self, from: &str, to: &str, openings: &[Opening]) -> MoveOutcome {
        if self.turn() != Turn::Player {
            return MoveOutcome::Illegal;
        }
        let legal = legal_moves(&self.board);
        let Some((_, played)) = legal
            .into_iter()
            .find(|(m, _)| m.from == from && m.to == to)
        else {
            return MoveOutcome::Illegal;
        };
        if self
            .next_move()
            .is_some_and(|next| next.from == from && next.to == to)
        {
            self.advance();
            return MoveOutcome::Correct;
        }
        let san = util::display_san_move(&self.board, played).to_string();
        let last_move = PlayedMove::new(&self.board, played, san.clone(), String::new());
        let mut board = self.board.clone();
        board.play(played);
        let attempted = Position::new(&board, Some(last_move));
        match self.mode {
            Mode::Learn => MoveOutcome::TakenBack { attempted },
            Mode::Practice | Mode::Snapshot => {
                self.wrong_moves += 1;
                self.wrong_moves_here += 1;
                MoveOutcome::WrongMove {
                    attempted,
                    other_openings: openings
                        .iter()
                        .filter(|opening| opening.calls_for(&self.board, &san))
                        .map(|opening| opening.name.clone())
                        .collect(),
                }
            }
        }
    }

    /// Plays the opponent's move if it is the opponent's turn.
    pub(crate) fn play_opponent_move(&mut self) {
        if self.turn() == Turn::Opponent {
            self.advance();
        }
    }

    fn next_move(&self) -> Option<&PlayedMove> {
        self.positions.get(self.step + 1)?.last_move.as_ref()
    }

    fn advance(&mut self) {
        let Some(next) = self.next_move() else { return };
        let played = util::parse_san_move(&self.board, &next.san)
            .expect("the moves of a line were checked when it was loaded");
        self.board.play(played);
        self.step += 1;
        self.wrong_moves_here = 0;
    }
}
