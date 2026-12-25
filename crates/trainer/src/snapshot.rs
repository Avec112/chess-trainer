//! Snapshots: single positions from the middle of Learned Lines.

use std::collections::{HashMap, HashSet, VecDeque};

use cozy_chess::{Board, util};
use jiff::civil::Date;

use crate::{
    Line, Opening, SnapshotProgress,
    content::{position_key, position_text},
    plan::Plan,
};

/// The most Snapshots in one session.
const MOST_SNAPSHOTS: usize = 10;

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

/// The ordering puts what to ask first at the front: Snapshots missed last time
/// before others, and then the ones tried longest ago.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct LastTry {
    pub(crate) is_right: bool,
    pub(crate) tried_on: Date,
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

/// The Snapshots for one session, in random order. Those never tried are chosen
/// first.
pub(crate) fn choose(
    mut snapshots: Vec<Snapshot>,
    last_tries: &HashMap<(String, String), LastTry>,
    random: &mut fastrand::Rng,
) -> Vec<Snapshot> {
    // Sorting keeps the random order of those that are equal.
    random.shuffle(&mut snapshots);
    snapshots.sort_by_key(|snapshot| {
        let key = (snapshot.opening_id.clone(), snapshot.position.clone());
        last_tries.get(&key).copied()
    });
    snapshots.truncate(MOST_SNAPSHOTS);
    random.shuffle(&mut snapshots);
    snapshots
}

/// A session with Snapshots, one of which the player is at.
pub(crate) struct SnapshotRound {
    pub(crate) current: Snapshot,
    /// `None` when the current Snapshot has returned after a Wrong Move.
    number: Option<usize>,
    total: usize,
    /// Those that follow, with their numbers.
    queue: VecDeque<(Option<usize>, Snapshot)>,
    right_first_try: usize,
    is_mixed: bool,
}

impl SnapshotRound {
    /// `None` without any Snapshots.
    pub(crate) fn new(snapshots: Vec<Snapshot>, is_mixed: bool) -> Option<Self> {
        let total = snapshots.len();
        let mut queue: VecDeque<_> = (1..).map(Some).zip(snapshots).collect();
        let (number, current) = queue.pop_front()?;
        Some(Self {
            current,
            number,
            total,
            queue,
            right_first_try: 0,
            is_mixed,
        })
    }

    /// Goes on to the next Snapshot. `None` after the last one.
    pub(crate) fn next(mut self) -> Option<Self> {
        (self.number, self.current) = self.queue.pop_front()?;
        Some(self)
    }

    pub(crate) fn is_retry(&self) -> bool {
        self.number.is_none()
    }

    /// Notes that the player has found the move in the current Snapshot.
    pub(crate) fn complete(&mut self, wrong_moves: u32) {
        if wrong_moves > 0 {
            self.queue.push_back((None, self.current.clone()));
        } else if !self.is_retry() {
            self.right_first_try += 1;
        }
    }

    pub(crate) fn progress(&self, is_complete: bool) -> SnapshotProgress {
        SnapshotProgress {
            number: self.number,
            total: self.total,
            left: self.queue.len(),
            right_first_try: self.right_first_try,
            opening_is_secret: self.is_mixed && !is_complete,
        }
    }
}
