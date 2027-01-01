//! Chooses the move of an opponent among the Engine's best, for when the player
//! plays on. The opponent is about as weak as the player's Level: it plays moves
//! that are somewhat worse than the best, but never gives a piece away.

use std::collections::HashSet;

use cozy_chess::Board;
use fastrand::Rng;
use serde::Serialize;

use crate::{ExploredMove, JudgedLine, Level, Score};

/// How many moves the player sees that the opponent considers.
const MOST_CONSIDERED: usize = 3;

/// The moves the opponent considers, as the UI shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Considered {
    /// At most three, the best first. Never empty.
    pub moves: Vec<ExploredMove>,
    /// Which of them it plays, counted from 0.
    pub plays: usize,
}

/// How much worse than the best a move may be, in hundredths of a pawn. Less
/// than a piece. A first guess, to be tuned when it is tried.
fn margin(level: Level) -> i32 {
    match level {
        Level::Beginner => 150,
        Level::Improving => 100,
        Level::Experienced => 50,
    }
}

/// A mate counts more than any number of pawns. A quicker one counts so much more
/// that no slower one is played: otherwise the opponent could put it off forever.
fn worth(score: Score) -> i32 {
    match score {
        Score::Pawns(hundredths) => hundredths.clamp(-50_000, 50_000),
        Score::Mate(moves @ 1..) => 200_000 - 1000 * moves.min(100),
        Score::Mate(_) => -100_000,
    }
}

/// `lines` are the Engine's best in the position, the best first. `None` if none
/// of them starts with a legal move.
pub(crate) fn consider(
    board: &Board,
    lines: &[JudgedLine],
    level: Level,
    random: &mut Rng,
) -> Option<Considered> {
    // The Engine is another program, so what it says is checked.
    let legal = lines.iter().filter_map(|line| {
        let considered = ExploredMove::read(board, line.moves.first()?)?;
        Some((worth(line.score), considered))
    });
    let legal: Vec<_> = legal.collect();
    let least = legal.iter().map(|(worth, _)| worth).max()? - margin(level);
    let mut possible: Vec<_> = legal
        .into_iter()
        .filter(|(worth, _)| *worth >= least)
        .map(|(_, considered)| considered)
        .collect();
    // A pawn that can become a queen or a rook is one move on the board.
    let mut seen = HashSet::new();
    possible.retain(|it: &ExploredMove| seen.insert((it.shown.from.clone(), it.shown.to.clone())));
    while possible.len() > MOST_CONSIDERED {
        possible.remove(random.usize(..possible.len()));
    }
    Some(Considered {
        plays: random.usize(..possible.len()),
        moves: possible,
    })
}
