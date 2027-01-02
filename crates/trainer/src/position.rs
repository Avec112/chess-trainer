//! Positions as the UI sees them, translated from the chess library.

use cozy_chess::{Board, Color, Move, Piece, Square};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Position {
    pub pieces: Vec<PlacedPiece>,
    /// The move that led here. `None` for the starting position.
    pub last_move: Option<PlayedMove>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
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
    pub(crate) fn new(board: &Board, played: Move, san: String, explanation: String) -> Self {
        Self {
            san,
            from: played.from.to_string(),
            to: shown_destination(board, played).to_string(),
            explanation,
        }
    }
}

/// A move given only by its squares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SquareMove {
    pub from: String,
    pub to: String,
}

/// The legal moves in a position, with one to a queen for all that a pawn can
/// become.
pub(crate) fn legal_moves(board: &Board) -> Vec<(SquareMove, Move)> {
    let mut legal = vec![];
    board.generate_moves(|moves| {
        legal.extend(
            moves
                .into_iter()
                .filter(|played| matches!(played.promotion, None | Some(Piece::Queen)))
                .map(|played| {
                    let from = played.from.to_string();
                    let to = shown_destination(board, played).to_string();
                    (SquareMove { from, to }, played)
                }),
        );
        false
    });
    legal
}

/// The legal move between two squares. `to` says what a pawn becomes, as in `e8n`.
/// Without it, a queen.
pub(crate) fn legal_move(board: &Board, from: &str, to: &str) -> Option<Move> {
    let (to, piece) = to.split_at_checked(2)?;
    let mut legal = legal_moves(board).into_iter();
    let (_, mut played) = legal.find(|(squares, _)| squares.from == from && squares.to == to)?;
    if !piece.is_empty() {
        let piece = piece.parse().ok()?;
        let can_become = [Piece::Queen, Piece::Rook, Piece::Bishop, Piece::Knight];
        if played.promotion.is_none() || !can_become.contains(&piece) {
            return None;
        }
        played.promotion = Some(piece);
    }
    Some(played)
}

/// The move written as `e2e4`, or `e1g1` for castling, and the position after
/// it. `None` if it is not legal.
pub(crate) fn play_uci(board: &Board, uci: &str) -> Option<(Move, Board)> {
    let played = cozy_chess::util::parse_uci_move(board, uci).ok()?;
    let mut after = board.clone();
    after.try_play(played).ok()?;
    Some((played, after))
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
