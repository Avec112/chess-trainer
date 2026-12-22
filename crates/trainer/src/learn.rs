//! Learn: the player follows arrows through a Line.

use cozy_chess::{Board, util};
use serde::Serialize;

use crate::{
    PlayedMove, Position, Side,
    position::{SquareMove, legal_moves},
};

/// What the UI shows at one point in a Learn session.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LearnView {
    /// The index of `position` in the Line. The starting position is 0.
    pub step: usize,
    pub position: Position,
    pub turn: Turn,
    /// The move the arrow points out. `None` when the Line is complete.
    pub next_move: Option<PlayedMove>,
    /// Empty unless it is the player's turn.
    pub legal_moves: Vec<SquareMove>,
    /// When the Line is complete: the Line to learn next, unless all are learned.
    pub next_line: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Turn {
    Player,
    Opponent,
    Complete,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveResult {
    pub outcome: MoveOutcome,
    pub session: LearnView,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum MoveOutcome {
    Correct,
    /// A legal move that is not the Line's. `attempted` is the position it led
    /// to, so the UI can show it before going back.
    TakenBack {
        attempted: Position,
    },
    Illegal,
}

pub(crate) struct LearnSession {
    pub(crate) line_id: String,
    side: Side,
    /// Every position in the Line, from start to end.
    positions: Vec<Position>,
    step: usize,
    board: Board,
}

impl LearnSession {
    pub(crate) fn new(line_id: String, side: Side, positions: Vec<Position>) -> Self {
        Self {
            line_id,
            side,
            positions,
            step: 0,
            board: Board::default(),
        }
    }

    pub(crate) fn view(&self) -> LearnView {
        let turn = self.turn();
        LearnView {
            step: self.step,
            position: self.positions[self.step].clone(),
            turn,
            next_move: self.next_move().cloned(),
            legal_moves: match turn {
                Turn::Player => legal_moves(&self.board)
                    .into_iter()
                    .map(|(m, _)| m)
                    .collect(),
                Turn::Opponent | Turn::Complete => vec![],
            },
            next_line: None,
        }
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

    pub(crate) fn play(&mut self, from: &str, to: &str) -> MoveOutcome {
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
        let last_move = PlayedMove::new(&self.board, played, san, String::new());
        let mut board = self.board.clone();
        board.play(played);
        MoveOutcome::TakenBack {
            attempted: Position::new(&board, Some(last_move)),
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
    }
}
