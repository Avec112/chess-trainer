//! What taking a piece leads to, when both sides go on taking on its square.

use std::cmp::Ordering;

use cozy_chess::{BitBoard, Board, Move, Piece, Rank, Square};
use serde::Serialize;

use crate::{
    ContentError, Position, Side,
    exercise::play,
    position::legal_moves,
    tactics::{ahead, piece_attacks, worth},
};

const MOST_ATTACKERS: u32 = 3;
const MOST_DEFENDERS: u32 = 5;

/// The captures on one square, one side after the other.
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

impl Outcome {
    fn of(total: i32) -> Self {
        match total {
            1.. => Self::Win,
            0 => Self::Even,
            _ => Self::Lose,
        }
    }
}

/// A piece that can be taken, where the player tells what it leads to. All that
/// is won or lost is the player's.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExchangeTask {
    pub id: String,
    /// The player's Side.
    pub side: Side,
    /// Whether the player takes. Otherwise the piece is theirs, and the opponent does.
    pub attacks: bool,
    pub fen: String,
    pub position: Position,
    /// The square of the piece.
    pub square: String,
    /// The squares of the pieces that attack it.
    pub attackers: Vec<String>,
    /// The squares of the pieces that defend it.
    pub defenders: Vec<String>,
    /// What happens when both sides do what is best for them.
    pub outcome: Outcome,
    /// What happens when all of them take, the cheapest first.
    pub exchange: Exchange,
}

/// The Exchange on a square when the side to move takes there. `None` if the
/// position, in FEN, or the square makes no sense, or nothing can be taken there.
pub fn exchange(fen: &str, square: &str) -> Option<Exchange> {
    on(&Board::from_fen(fen, false).ok()?, square.parse().ok()?)
}

/// The Exchange where the pieces on these squares take one after the other.
/// `None` if one of them cannot take when its turn comes.
pub fn exchange_in_order(fen: &str, square: &str, order: &[String]) -> Option<Exchange> {
    let start = Board::from_fen(fen, false).ok()?;
    let square = square.parse().ok()?;
    let mut board = start.clone();
    let mut played = vec![];
    for from in order {
        let from: Square = from.parse().ok()?;
        let mut possible = captures(&board, square).into_iter();
        let next = possible.find(|it| it.from == from)?;
        board.play(next);
        played.push(next);
    }
    Some(Exchange::new(&start, played))
}

fn on(start: &Board, square: Square) -> Option<Exchange> {
    let (_, moves) = best_capture(start, square)?;
    Some(Exchange::new(start, moves))
}

impl Exchange {
    /// `captures` are legal from `start`, one after the other.
    fn new(start: &Board, captures: Vec<Move>) -> Self {
        let player = start.side_to_move();
        let mut board = start.clone();
        let steps: Vec<_> = captures
            .into_iter()
            .map(|played| {
                let (after, position) = play(&board, played);
                let gain = ahead(&after, player) - ahead(&board, player);
                board = after;
                ExchangeStep { position, gain }
            })
            .collect();
        let total = steps.iter().map(|step| step.gain).sum();
        Self { steps, total }
    }

    /// What the other side wins.
    pub fn for_defender(mut self) -> Self {
        self.total = -self.total;
        for step in &mut self.steps {
            step.gain = -step.gain;
        }
        self
    }

    /// All that can take on the square do so in turn, also when it costs them.
    fn played_out(start: &Board, square: Square) -> Self {
        let mut board = start.clone();
        let mut played = vec![];
        while let Some(&next) = captures(&board, square).first() {
            board.play(next);
            played.push(next);
        }
        Self::new(start, played)
    }
}

/// The legal captures on the square, the cheapest piece first.
fn captures(board: &Board, square: Square) -> Vec<Move> {
    if board.color_on(square) != Some(!board.side_to_move()) {
        return vec![];
    }
    let moves = legal_moves(board).into_iter().map(|(_, played)| played);
    let mut captures: Vec<_> = moves.filter(|played| played.to == square).collect();
    captures.sort_by_key(|played| worth(board, played.from));
    captures
}

/// What the side to move wins at most when it has to take on the square, and the
/// captures from there. Both sides take with the cheapest piece if it is as good
/// as another. `None` if it cannot take there.
fn best_capture(board: &Board, square: Square) -> Option<(i32, Vec<Move>)> {
    let side = board.side_to_move();
    let mut best: Option<(i32, Vec<Move>)> = None;
    for played in captures(board, square) {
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
        let (own, others) = (values(attackers), values(defenders));
        let (total, _) = best_capture(&board, target)?;
        // Otherwise a check or a pin comes up on the way.
        if total != trade(worth(&board, target), &own, &others) {
            return None;
        }
        let squares = |side: BitBoard| side.into_iter().map(|it| it.to_string()).collect();
        Some(Self {
            id: id.to_owned(),
            side: Side::to_move(&board),
            attacks: true,
            fen: fen.to_owned(),
            position: Position::new(&board, None),
            square: square.to_owned(),
            attackers: squares(attackers),
            defenders: squares(defenders),
            outcome: Outcome::of(total),
            exchange: Exchange::played_out(&board, target),
        })
    }

    /// The same for the player whose piece it is.
    fn for_defender(mut self) -> Self {
        self.side = match self.side {
            Side::White => Side::Black,
            Side::Black => Side::White,
        };
        self.attacks = false;
        self.outcome = match self.outcome {
            Outcome::Win => Outcome::Lose,
            Outcome::Even => Outcome::Even,
            Outcome::Lose => Outcome::Win,
        };
        self.exchange = self.exchange.for_defender();
        self
    }

    /// Whether counting gives the answer: more Attackers than Defenders win, as
    /// many are even and fewer lose. It must be so both when all of them take and
    /// when both sides do what is best, or the player would learn what is not true.
    pub fn is_for_counting(&self) -> bool {
        let counted = match self.attackers.len().cmp(&self.defenders.len()) {
            Ordering::Greater => Outcome::Win,
            Ordering::Equal => Outcome::Even,
            Ordering::Less => Outcome::Lose,
        };
        self.outcome == counted && Outcome::of(self.exchange.total) == counted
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
pub(crate) const COUNT_ROUND: &[(usize, usize)] = &[(1, 4), (2, 3), (3, 3)];
pub(crate) const TRADE_ROUND: &[(usize, usize)] = &[(1, 10)];

/// The tasks, and which of them the player has not got yet.
pub(crate) struct ExchangeTasks {
    all: Vec<ExchangeTask>,
    left: Vec<ExchangeTask>,
}

impl ExchangeTasks {
    pub(crate) fn new(all: Vec<ExchangeTask>) -> Self {
        Self { all, left: vec![] }
    }

    /// The player attacks in the first half, and defends in the other. Each half
    /// has the fewest Attackers first.
    pub(crate) fn next_round(
        &mut self,
        in_round: &[(usize, usize)],
        random: &mut fastrand::Rng,
    ) -> Vec<ExchangeTask> {
        let mut round = vec![];
        for &(attackers, count) in in_round {
            let has_same = |it: &ExchangeTask| it.attackers.len() == attackers;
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
        let (mut attack, mut defend) = (vec![], vec![]);
        for (index, task) in round.into_iter().enumerate() {
            if index % 2 == 0 {
                attack.push(task);
            } else {
                defend.push(task.for_defender());
            }
        }
        attack.append(&mut defend);
        attack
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
