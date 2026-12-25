//! What openings are called, for games from a site that does not say it the way
//! Lichess does.

use std::{collections::HashMap, sync::LazyLock};

use cozy_chess::{Board, util};

use crate::content::position_key;

/// A name without variations and the moves to it on each line.
const NAMES: &str = include_str!("../../../content/opening-names.tsv");

struct Names {
    by_position: HashMap<u64, &'static str>,
    /// The most moves by White and Black to any of them.
    longest: usize,
}

static SHIPPED: LazyLock<Names> = LazyLock::new(|| {
    let mut names = Names {
        by_position: HashMap::new(),
        longest: 0,
    };
    for line in NAMES.lines() {
        let (name, moves) = line.split_once('\t').expect("every line has a name");
        let positions = positions(moves);
        names.longest = names.longest.max(positions.len());
        let last = positions.last().expect("every opening has moves");
        names.by_position.insert(*last, name);
    }
    names
});

/// The name Lichess gives a game with these moves, without variations: that of
/// the last position that has one. The moves are in standard notation, separated
/// by spaces. `None` if no position has a name.
pub fn opening_name(moves: &str) -> Option<&'static str> {
    let names = &*SHIPPED;
    let first = moves.split_whitespace().take(names.longest);
    let positions = positions(&first.collect::<Vec<_>>().join(" "));
    let mut last = positions.iter().rev();
    last.find_map(|key| names.by_position.get(key).copied())
}

/// The positions after each move, until one that cannot be read.
fn positions(moves: &str) -> Vec<u64> {
    let mut board = Board::default();
    let mut positions = vec![];
    for san in moves.split_whitespace() {
        let Ok(played) = util::parse_san_move(&board, san) else {
            break;
        };
        board.play(played);
        positions.push(position_key(&board));
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shipped_move_can_be_read() {
        for line in NAMES.lines() {
            let (name, moves) = line.split_once('\t').unwrap();
            assert!(!name.is_empty() && !name.contains(':'), "{line}");
            let count = moves.split_whitespace().count();
            assert_eq!(positions(moves).len(), count, "{line}");
        }
    }
}
