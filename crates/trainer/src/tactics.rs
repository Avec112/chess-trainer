//! Finds the tactic in a line of the player's move, the reply and the player's
//! next move. The themes of Lichess alone are too wide, most of all for pins.

use cozy_chess::{
    BitBoard, Board, Color, Move, Piece, Square, get_between_rays, get_bishop_moves,
    get_king_moves, get_knight_moves, get_pawn_attacks, get_rook_moves,
};

use crate::{Motif, exercise::find_mate, position::play_uci};

struct Line {
    start: Board,
    first: Move,
    after_first: Board,
    reply: Move,
    last: Move,
}

/// The only tactic in a line of three moves, written as `d5c7 e8d7 c7a8`, from a
/// position in FEN: a Fork, Pin, Skewer or Discovered Attack. `None` if there
/// are several, or none.
pub fn tactic(position: &str, line: &str) -> Option<Motif> {
    find(&Board::from_fen(position, false).ok()?, line)
}

/// The only tactic in the solution. `None` if there are several, since a mixed
/// session must not have two right names for one exercise.
pub(crate) fn find(position: &Board, solution: &str) -> Option<Motif> {
    let line = Line::read(position, solution)?;
    let mut found = [
        (Motif::Fork, line.is_fork()),
        (Motif::Pin, line.is_pin()),
        (Motif::Skewer, line.is_skewer()),
        (Motif::DiscoveredAttack, line.is_discovered_attack()),
    ]
    .into_iter()
    .filter_map(|(motif, is_found)| is_found.then_some(motif));
    found.next().filter(|_| found.next().is_none())
}

impl Line {
    /// `None` also when the player could mate at once, which the app takes as
    /// right, when the first move takes a piece, so that the gain comes from the
    /// tactic, and when the player ends up with no gain.
    fn read(start: &Board, solution: &str) -> Option<Self> {
        let moves: Vec<_> = solution.split(' ').collect();
        let [first, reply, last] = moves[..] else {
            return None;
        };
        let (first, after_first) = play_uci(start, first)?;
        let (reply, after_reply) = play_uci(&after_first, reply)?;
        let (last, after_last) = play_uci(&after_reply, last)?;
        // A queen is what the player tries first. With another piece it is another exercise.
        let is_allowed = |played: Move| matches!(played.promotion, None | Some(Piece::Queen));
        if !is_allowed(first) || !is_allowed(last) {
            return None;
        }
        let player = start.side_to_move();
        let gain = ahead(&after_last, player) - ahead(start, player);
        let line = Self {
            start: start.clone(),
            first,
            reply,
            last,
            after_first,
        };
        // Castling is written as the king taking its own rook.
        let takes_piece = start.color_on(line.first.to) == Some(!start.side_to_move())
            && worth(start, line.first.to) > 1;
        let can_mate = find_mate(start).is_some() || find_mate(&after_reply).is_some();
        (gain > 0 && !takes_piece && !can_mate).then_some(line)
    }

    /// Whether the last move takes a piece that stood there before the reply too.
    fn takes_waiting_piece(&self) -> bool {
        let Self {
            after_first, last, ..
        } = self;
        self.reply.to != last.to
            && self.reply.from != last.to
            && after_first.color_on(last.to) == Some(after_first.side_to_move())
            && worth(after_first, last.to) > 1
    }

    /// The moved piece has two targets, and takes one that it did not attack.
    fn is_fork(&self) -> bool {
        let targets = targets(&self.after_first, self.first.to);
        self.takes_waiting_piece()
            && self.last.from == self.first.to
            && targets.len() >= 2
            && targets.has(self.last.to)
            && !attacks(&self.start, self.first.from).has(self.last.to)
    }

    /// The moved piece pins a piece to the king, and that piece is taken. Or it
    /// takes the pinner, is worth more, and is taken back.
    fn is_pin(&self) -> bool {
        let board = &self.after_first;
        let pinner = self.first.to;
        let king = board.king(board.side_to_move());
        let pins = |square| {
            is_slider(board, pinner)
                && board.pinned().has(square)
                && attacks(board, pinner).has(square)
                && get_between_rays(pinner, king).has(square)
        };
        let pinned = self.reply.from;
        let takes_pinner = self.reply.to == pinner
            && self.last.to == pinner
            && pins(pinned)
            && worth(board, pinned) > worth(board, pinner);
        takes_pinner || (self.takes_waiting_piece() && pins(self.last.to))
    }

    /// The moved piece has a target with a piece behind it, worth the same or
    /// less. The front one moves, and the one behind is taken.
    fn is_skewer(&self) -> bool {
        let board = &self.after_first;
        let (attacker, front, back) = (self.first.to, self.reply.from, self.last.to);
        self.takes_waiting_piece()
            && self.last.from == attacker
            && is_slider(board, attacker)
            && targets(board, attacker).has(front)
            && get_between_rays(attacker, back) & board.occupied() == front.bitboard()
            && worth(board, front) >= worth(board, back)
    }

    /// The move leaves the line between an own piece and a target, which that
    /// piece takes. Or the target is the king, and the piece that moved takes a
    /// target of its own.
    fn is_discovered_attack(&self) -> bool {
        let board = &self.after_first;
        let opponent = board.side_to_move();
        let Move { from, to, .. } = self.last;
        let is_opened = |behind, target| {
            behind != self.first.to
                && is_slider(board, behind)
                && targets(board, behind).has(target)
                && get_between_rays(behind, target).has(self.first.from)
        };
        let king = board.king(opponent);
        let opens_check = || {
            let mut own = board.colors(!opponent).into_iter();
            own.any(|behind| is_opened(behind, king))
        };
        self.takes_waiting_piece()
            && (is_opened(from, to)
                || from == self.first.to && targets(board, from).has(to) && opens_check())
    }
}

/// How much more the pieces of a side are worth than those of the other.
pub(crate) fn ahead(board: &Board, side: Color) -> i32 {
    let total = |color| -> i32 {
        let pieces = board.colors(color).into_iter();
        pieces.map(|square| worth(board, square)).sum()
    };
    total(side) - total(!side)
}

pub(crate) fn worth(board: &Board, square: Square) -> i32 {
    match board.piece_on(square) {
        None => 0,
        Some(Piece::Pawn) => 1,
        Some(Piece::Knight | Piece::Bishop) => 3,
        Some(Piece::Rook) => 5,
        Some(Piece::Queen) => 9,
        Some(Piece::King) => 100,
    }
}

fn is_slider(board: &Board, square: Square) -> bool {
    let piece = board.piece_on(square);
    matches!(piece, Some(Piece::Bishop | Piece::Rook | Piece::Queen))
}

/// The squares that the piece attacks.
fn attacks(board: &Board, square: Square) -> BitBoard {
    let color = board.color_on(square).unwrap_or(Color::White);
    board.piece_on(square).map_or(BitBoard::EMPTY, |piece| {
        piece_attacks(piece, color, square, board.occupied())
    })
}

/// The squares that a piece attacks by the way it moves, also if it is pinned.
pub(crate) fn piece_attacks(
    piece: Piece,
    color: Color,
    from: Square,
    occupied: BitBoard,
) -> BitBoard {
    match piece {
        Piece::Pawn => get_pawn_attacks(from, color),
        Piece::Knight => get_knight_moves(from),
        Piece::Bishop => get_bishop_moves(from, occupied),
        Piece::Rook => get_rook_moves(from, occupied),
        Piece::Queen => get_bishop_moves(from, occupied) | get_rook_moves(from, occupied),
        Piece::King => get_king_moves(from),
    }
}

/// The opponent's pieces that the piece on `from` threatens: the king, one worth
/// more than itself, or one that nothing guards. Never a pawn.
fn targets(board: &Board, from: Square) -> BitBoard {
    // Castling leaves the square it is written as empty.
    let Some(own) = board.color_on(from) else {
        return BitBoard::EMPTY;
    };
    let enemies = board.colors(!own);
    let is_target = |&square: &Square| {
        let is_guarded = || {
            enemies
                .into_iter()
                .any(|guard| attacks(board, guard).has(square))
        };
        worth(board, square) > 1 && (worth(board, square) > worth(board, from) || !is_guarded())
    };
    (attacks(board, from) & enemies)
        .into_iter()
        .filter(is_target)
        .collect()
}
