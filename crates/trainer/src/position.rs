//! Positions as the UI sees them, translated from the chess library.

use cozy_chess::{Board, Color, Move, Piece, Square, util};
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub pieces: Vec<PlacedPiece>,
    /// The move that led here. `None` for the starting position.
    pub last_move: Option<PlayedMove>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlacedPiece {
    /// Color and kind, such as `wK` or `bN`.
    pub piece: String,
    pub square: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayedMove {
    pub san: String,
    pub from: String,
    pub to: String,
    pub explanation: String,
}

impl Position {
    pub(crate) fn new(board: &Board, last_move: Option<PlayedMove>) -> Self {
        let pieces = Square::ALL
            .into_iter()
            .filter_map(|square| {
                let color = match board.color_on(square)? {
                    Color::White => 'w',
                    Color::Black => 'b',
                };
                let kind = char::from(board.piece_on(square)?).to_ascii_uppercase();
                Some(PlacedPiece {
                    piece: format!("{color}{kind}"),
                    square: square.to_string(),
                })
            })
            .collect();
        Self { pieces, last_move }
    }
}

impl PlayedMove {
    /// Describes a legal move. `board` is the position before it is played.
    pub(crate) fn new(board: &Board, played: Move, explanation: &str) -> Self {
        Self {
            san: util::display_san_move(board, played).to_string(),
            from: played.from.to_string(),
            to: shown_destination(board, played).to_string(),
            explanation: explanation.to_owned(),
        }
    }
}

/// The chess library writes castling as the king capturing its own rook.
/// Players see the king move two squares.
fn shown_destination(board: &Board, played: Move) -> Square {
    let castles = board.piece_on(played.from) == Some(Piece::King)
        && board.color_on(played.to) == Some(board.side_to_move());
    if !castles {
        return played.to;
    }
    let file = if played.to.file() > played.from.file() {
        cozy_chess::File::G
    } else {
        cozy_chess::File::C
    };
    Square::new(file, played.from.rank())
}
