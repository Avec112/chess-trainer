//! Snapshots: single positions from the middle of Learned Lines.

use std::collections::{HashMap, HashSet};

use cozy_chess::{Board, util};

use crate::{
    Line, Opening,
    content::{position_key, position_text},
    plan::Plan,
};

/// A position where the player is to move.
#[derive(Debug, Clone)]
pub(crate) struct Snapshot {
    pub(crate) opening_id: String,
    /// A Line that goes through the position.
    pub(crate) line_id: String,
    /// How many moves of the Line come before the position.
    pub(crate) step: usize,
    /// Identifies the position in what is stored.
    pub(crate) position: String,
}

/// Every Snapshot in the Learned Lines of these Openings, each position once. It
/// is left out if the Openings call for different moves there.
pub(crate) fn find<'a>(
    openings: impl IntoIterator<Item = &'a Opening>,
    plan: &Plan,
) -> Vec<Snapshot> {
    let mut snapshots = vec![];
    let mut moves: HashMap<u64, &str> = HashMap::new();
    let mut ambiguous = HashSet::new();
    let mut found = HashSet::new();
    for opening in openings {
        for line in &opening.lines {
            let end = plan.learned_to(line).unwrap_or(0);
            for (step, board, san) in positions(opening, line, end) {
                let key = position_key(&board);
                if *moves.entry(key).or_insert(san) != san {
                    ambiguous.insert(key);
                }
                if step >= opening.shows && found.insert(key) {
                    let snapshot = Snapshot {
                        opening_id: opening.id.clone(),
                        line_id: line.id.clone(),
                        step,
                        position: position_text(&board),
                    };
                    snapshots.push((key, snapshot));
                }
            }
        }
    }
    snapshots.retain(|(key, _)| !ambiguous.contains(key));
    snapshots
        .into_iter()
        .map(|(_, snapshot)| snapshot)
        .collect()
}

/// The ids of all Learned Lines that go through a Snapshot.
pub(crate) fn lines_through<'a>(
    snapshot: &Snapshot,
    openings: &'a [Opening],
    plan: &Plan,
) -> Vec<&'a str> {
    let lines = openings
        .iter()
        .flat_map(|opening| opening.lines.iter().map(move |line| (opening, line)));
    lines
        .filter(|(opening, line)| {
            let end = plan.learned_to(line).unwrap_or(0);
            let mut positions = positions(opening, line, end).into_iter();
            positions.any(|(_, board, _)| position_text(&board) == snapshot.position)
        })
        .map(|(_, line)| line.id.as_str())
        .collect()
}

/// Every position where the player is to move in the first `end` moves of a Line,
/// with the number of moves before it and the right move.
pub(crate) fn positions<'a>(
    opening: &'a Opening,
    line: &Line,
    end: usize,
) -> Vec<(usize, Board, &'a str)> {
    let mut board = Board::default();
    let mut positions = vec![];
    for step in 0..end {
        let san = opening.san(line.path[step + 1]);
        if opening.side.is_to_move(&board) {
            positions.push((step, board.clone(), san));
        }
        let played = util::parse_san_move(&board, san)
            .expect("the moves of a line were checked when it was loaded");
        board.play(played);
    }
    positions
}
