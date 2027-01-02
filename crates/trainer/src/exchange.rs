//! What taking a piece leads to, when both sides go on taking on its square.

use cozy_chess::{BitBoard, Board, Move, Piece, Rank, Square};
use serde::Serialize;

use crate::{
    ContentError, Position, Side, SquareMove,
    exercise::play,
    play_on::moves_left,
    position::legal_moves,
    tactics::{ahead, piece_attacks, worth},
};

const QUEEN: i32 = 9;
const MOST_ATTACKERS: u32 = 3;
const MOST_DEFENDERS: u32 = 4;

/// The captures on one square, until a side would lose by going on.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Exchange {
    pub steps: Vec<ExchangeStep>,
    /// What the player wins, below 0 if they lose.
    pub total: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExchangeStep {
    /// The position after the capture.
    pub position: Position,
    /// What the player wins by it, below 0 when the opponent takes.
    pub gain: i32,
}

/// What happens to the player who takes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    Win,
    Even,
    Lose,
}

/// What the player lacks to take without losing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Missing {
    /// One more Attacker is enough, whatever piece it is.
    Attacker,
    CheaperPiece,
}

/// A piece of the opponent, where the player tells what taking it leads to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExchangeTask {
    pub id: String,
    pub side: Side,
    pub position: Position,
    /// The square of the piece.
    pub square: String,
    pub legal_moves: Vec<SquareMove>,
    pub attackers: u32,
    pub defenders: u32,
    pub outcome: Outcome,
    pub exchange: Exchange,
    /// `None` unless the player loses by it.
    pub missing: Option<Missing>,
}

/// The Exchange on a square when the side to move takes there. `None` if the
/// position, in FEN, or the square makes no sense, or nothing can be taken there.
pub fn exchange(fen: &str, square: &str) -> Option<Exchange> {
    on(&Board::from_fen(fen, false).ok()?, square.parse().ok()?)
}

fn on(start: &Board, square: Square) -> Option<Exchange> {
    let (total, moves) = best_capture(start, square)?;
    let player = start.side_to_move();
    let mut board = start.clone();
    let steps = moves.into_iter().map(|played| {
        let (after, position) = play(&board, played);
        let gain = ahead(&after, player) - ahead(&board, player);
        board = after;
        ExchangeStep { position, gain }
    });
    Some(Exchange {
        steps: steps.collect(),
        total,
    })
}

/// What the side to move wins at most when it has to take on the square, and the
/// captures from there. Both sides take with the cheapest piece if it is as good
/// as another. `None` if it cannot take there.
fn best_capture(board: &Board, square: Square) -> Option<(i32, Vec<Move>)> {
    let side = board.side_to_move();
    if board.color_on(square) != Some(!side) {
        return None;
    }
    let moves = legal_moves(board).into_iter().map(|(_, played)| played);
    let mut captures: Vec<_> = moves.filter(|played| played.to == square).collect();
    captures.sort_by_key(|played| worth(board, played.from));
    let mut best: Option<(i32, Vec<Move>)> = None;
    for played in captures {
        let mut after = board.clone();
        after.play(played);
        let gain = ahead(&after, side) - ahead(board, side);
        // The other side stops only if it loses by going on, so that the player
        // sees what the count leads to.
        let (lost, replies) = best_capture(&after, square)
            .filter(|(won, _)| *won >= 0)
            .unwrap_or_default();
        let total = gain - lost;
        if best.as_ref().is_none_or(|(most, _)| total > *most) {
            best = Some((total, [vec![played], replies].concat()));
        }
    }
    best
}

impl ExchangeTask {
    /// `None` also where counting is not simple: when a piece that counts is a
    /// king, is pinned or has another behind it, or a pawn would promote.
    pub fn read(id: &str, fen: &str, square: &str) -> Option<Self> {
        let board = Board::from_fen(fen, false).ok()?;
        let target: Square = square.parse().ok()?;
        let player = board.side_to_move();
        if board.color_on(target) != Some(!player) || board.piece_on(target) == Some(Piece::King) {
            return None;
        }
        let reaching = |occupied: BitBoard| -> BitBoard {
            let reaches = |&from: &Square| {
                let (piece, color) = (board.piece_on(from), board.color_on(from));
                piece.zip(color).is_some_and(|(piece, color)| {
                    piece_attacks(piece, color, from, occupied).has(target)
                })
            };
            occupied.into_iter().filter(reaches).collect()
        };
        let all = reaching(board.occupied());
        let (attackers, defenders) = (all & board.colors(player), all & board.colors(!player));
        // It is not possible to pass in check, and counting does not show a check.
        let pinned = board.pinned() & attackers | board.null_move()?.pinned() & defenders;
        let is_simple = (1..=MOST_ATTACKERS).contains(&attackers.len())
            && defenders.len() <= MOST_DEFENDERS
            && (all & board.pieces(Piece::King)).is_empty()
            && pinned.is_empty()
            && reaching(board.occupied() - all).is_empty()
            && !(matches!(target.rank(), Rank::First | Rank::Eighth)
                && !(all & board.pieces(Piece::Pawn)).is_empty());
        if !is_simple {
            return None;
        }
        let values = |side: BitBoard| {
            let mut values: Vec<_> = side.into_iter().map(|it| worth(&board, it)).collect();
            values.sort_unstable();
            values
        };
        let (mut own, others) = (values(attackers), values(defenders));
        let exchange = on(&board, target)?;
        // Otherwise a check or a pin comes up on the way.
        if exchange.total != trade(worth(&board, target), &own, &others) {
            return None;
        }
        let outcome = match exchange.total {
            1.. => Outcome::Win,
            0 => Outcome::Even,
            _ => Outcome::Lose,
        };
        // A queen helps the least, since it takes last.
        own.push(QUEEN);
        let missing = (outcome == Outcome::Lose).then(|| {
            if trade(worth(&board, target), &own, &others) >= 0 {
                Missing::Attacker
            } else {
                Missing::CheaperPiece
            }
        });
        Some(Self {
            id: id.to_owned(),
            side: Side::to_move(&board),
            position: Position::new(&board, None),
            square: square.to_owned(),
            legal_moves: moves_left(&board),
            attackers: attackers.len(),
            defenders: defenders.len(),
            outcome,
            exchange,
            missing,
        })
    }

    /// Whether the answer is right for one who counts, but does not look at what
    /// the pieces are worth.
    pub fn counting_is_right(&self) -> bool {
        let counted = match self.attackers.cmp(&self.defenders) {
            std::cmp::Ordering::Greater => Outcome::Win,
            std::cmp::Ordering::Equal => Outcome::Even,
            std::cmp::Ordering::Less => Outcome::Lose,
        };
        self.outcome == counted
    }
}

/// Reads a file with `id,fen,square` in each row. No tasks without a file.
pub(crate) fn read_tasks(file: Option<&str>) -> Result<Vec<ExchangeTask>, ContentError> {
    let read = |row: &str| {
        let mut fields = row.split(',');
        let mut field = || fields.next().unwrap_or_default();
        let (id, fen, square) = (field(), field(), field());
        ExchangeTask::read(id, fen, square)
            .ok_or_else(|| ContentError::InvalidExercise { id: id.to_owned() })
    };
    file.unwrap_or_default().lines().map(read).collect()
}

/// How many tasks a round has with each number of Attackers.
const IN_ROUND: [(u32, usize); 3] = [(1, 4), (2, 3), (3, 3)];

/// The tasks, and which of them the player has not got yet.
pub(crate) struct ExchangeTasks {
    all: Vec<ExchangeTask>,
    left: Vec<ExchangeTask>,
}

impl ExchangeTasks {
    pub(crate) fn new(all: Vec<ExchangeTask>) -> Self {
        Self { all, left: vec![] }
    }

    pub(crate) fn next_round(&mut self, random: &mut fastrand::Rng) -> Vec<ExchangeTask> {
        let mut round = vec![];
        for (attackers, count) in IN_ROUND {
            let has_same = |it: &ExchangeTask| it.attackers == attackers;
            if self.left.iter().filter(|it| has_same(it)).count() < count {
                self.left.retain(|it| !has_same(it));
                let again = self.all.iter().filter(|it| has_same(it));
                self.left.extend(again.cloned());
            }
            random.shuffle(&mut self.left);
            for _ in 0..count {
                let next = self.left.iter().position(has_same);
                round.extend(next.map(|index| self.left.swap_remove(index)));
            }
        }
        round
    }
}

/// What the side with `own` wins when it has to take a piece worth `target`, and
/// then each side goes on as long as it wins by it. The cheapest come first.
fn trade(target: i32, own: &[i32], others: &[i32]) -> i32 {
    match own {
        [] => 0,
        [first, rest @ ..] => target - trade(*first, others, rest).max(0),
    }
}
