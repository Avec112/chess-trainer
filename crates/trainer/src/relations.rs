//! What each piece attacks and defends, worked out from the pieces alone, by the
//! way they move. So a pinned piece counts, and one behind another does not.

use cozy_chess::{BitBoard, Color, File, Piece, Rank, Square};
use serde::Serialize;

use crate::{PlacedPiece, SquareMove, tactics::piece_attacks};

/// How a piece hangs together with the others.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Relation {
    /// Color and kind, such as `wK`. After a move, what a pawn became.
    pub piece: String,
    pub square: String,
    /// The squares of the enemy pieces it attacks.
    pub attacks: Vec<String>,
    /// The squares of the pieces of its own side it defends. Never the king,
    /// which cannot be taken.
    pub defends: Vec<String>,
    pub attacked_by: usize,
    pub defended_by: usize,
}

#[derive(Clone, Copy)]
struct Placed {
    square: Square,
    piece: Piece,
    color: Color,
}

/// How the pieces hang together, one for each of them. With `after`, how it would
/// be when that move is made. `None` if the pieces or the move make no sense.
/// Whether the move is legal is not checked.
pub fn relations(pieces: &[PlacedPiece], after: Option<&SquareMove>) -> Option<Vec<Relation>> {
    let mut placed = vec![];
    for it in pieces {
        let it = read(it)?;
        if on(&placed, it.square).is_some() {
            return None;
        }
        placed.push(it);
    }
    if let Some(SquareMove { from, to }) = after {
        play(&mut placed, from.parse().ok()?, to.parse().ok()?)?;
    }
    let occupied: BitBoard = placed.iter().map(|it| it.square).collect();
    let reaches = |from: &Placed, to: &Placed| {
        piece_attacks(from.piece, from.color, from.square, occupied).has(to.square)
            && (from.color != to.color || to.piece != Piece::King)
    };
    let relation = |it: &Placed| {
        let (own, enemies): (Vec<&Placed>, Vec<&Placed>) =
            placed.iter().partition(|other| other.color == it.color);
        let reached = |others: &[&Placed]| {
            let others = others.iter().filter(|other| reaches(it, other));
            others.map(|other| other.square.to_string()).collect()
        };
        let reached_by = |others: &[&Placed]| others.iter().filter(|by| reaches(by, it)).count();
        Relation {
            piece: name(it),
            square: it.square.to_string(),
            attacks: reached(&enemies),
            defends: reached(&own),
            attacked_by: reached_by(&enemies),
            defended_by: reached_by(&own),
        }
    };
    Some(placed.iter().map(relation).collect())
}

fn read(PlacedPiece { piece, square }: &PlacedPiece) -> Option<Placed> {
    let mut letters = piece.chars();
    let color = match letters.next()? {
        'w' => Color::White,
        'b' => Color::Black,
        _ => return None,
    };
    Some(Placed {
        square: square.parse().ok()?,
        piece: letters.as_str().to_ascii_lowercase().parse().ok()?,
        color,
    })
}

/// Color and kind, as in `PlacedPiece`.
fn name(placed: &Placed) -> String {
    let color = match placed.color {
        Color::White => 'w',
        Color::Black => 'b',
    };
    let kind = char::from(placed.piece).to_ascii_uppercase();
    format!("{color}{kind}")
}

fn on(placed: &[Placed], square: Square) -> Option<usize> {
    placed.iter().position(|it| it.square == square)
}

/// Makes the move, as the board shows it: the king castles by moving two squares.
fn play(placed: &mut Vec<Placed>, from: Square, to: Square) -> Option<()> {
    let Placed { piece, color, .. } = placed[on(placed, from)?];
    let changes_file = from.file() != to.file();
    let taken = if piece == Piece::Pawn && changes_file && on(placed, to).is_none() {
        // En passant.
        Square::new(to.file(), from.rank())
    } else {
        to
    };
    placed.retain(|it| it.square != taken || it.square == from);
    let moved = on(placed, from)?;
    placed[moved].square = to;
    if piece == Piece::Pawn && to.rank() == Rank::Eighth.relative_to(color) {
        placed[moved].piece = Piece::Queen;
    }
    if piece == Piece::King && from.file() == File::E && matches!(to.file(), File::C | File::G) {
        let (corner, beside) = match to.file() {
            File::C => (File::A, File::D),
            _ => (File::H, File::F),
        };
        if let Some(rook) = on(placed, Square::new(corner, from.rank())) {
            placed[rook].square = Square::new(beside, from.rank());
        }
    }
    Some(())
}
