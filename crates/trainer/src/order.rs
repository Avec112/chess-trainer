//! In what order to learn Lines: the most common reply that the player has no
//! answer to comes first.

use std::cmp::Ordering;

use crate::{
    Level, Opening,
    frequencies::{Frequencies, moves_key},
};

/// Lines from one or more Openings, with how common their replies are.
pub(crate) struct Branches<'a> {
    branches: Vec<Branch<'a>>,
}

struct Branch<'a> {
    moves: Vec<&'a str>,
    /// How often, from 0 to 1, each move is played rather than another one in
    /// these Lines. 1 where no Line has another move, or nothing is counted.
    shares: Vec<f64>,
}

impl<'a> Branches<'a> {
    /// Each path starts at the starting position of its Opening.
    pub(crate) fn new(
        paths: &[(&'a Opening, &'a [usize])],
        frequencies: &Frequencies,
        level: Level,
    ) -> Self {
        let moves = |&(opening, path): &(&'a Opening, &'a [usize])| {
            let moves = path[1..].iter().map(|&node| opening.san(node));
            moves.collect::<Vec<_>>()
        };
        let lines: Vec<_> = paths.iter().map(moves).collect();
        let share = |moves: &[&str], step: usize| {
            let parts = |other: &Vec<&str>| {
                other.len() > step && other[..step] == moves[..step] && other[step] != moves[step]
            };
            if !lines.iter().any(parts) {
                return 1.0;
            }
            let share = frequencies.reply_share(level, &moves_key(&moves[..step]), moves[step]);
            share.unwrap_or(1.0)
        };
        let branch = |moves: &Vec<&'a str>| Branch {
            shares: (0..moves.len()).map(|step| share(moves, step)).collect(),
            moves: moves.clone(),
        };
        Self {
            branches: lines.iter().map(branch).collect(),
        }
    }

    /// The indexes of the paths as in a tree where the most common reply comes
    /// first at every point.
    pub(crate) fn in_tree_order(&self) -> Vec<usize> {
        let mut order: Vec<_> = (0..self.branches.len()).collect();
        order.sort_by(|&a, &b| self.compare(a, b));
        order
    }

    fn compare(&self, a: usize, b: usize) -> Ordering {
        let split = self.shared_moves(a, b);
        let share = |index: usize| self.branches[index].shares.get(split);
        let (Some(share_a), Some(share_b)) = (share(a), share(b)) else {
            // One path is the start of the other, and comes first.
            let length = |index: usize| self.branches[index].moves.len();
            return length(a).cmp(&length(b)).then(a.cmp(&b));
        };
        // Replies that are equally common keep the order of the files.
        let first_with_reply = |index: usize| {
            let mut others = 0..self.branches.len();
            others.position(|other| self.shared_moves(index, other) > split)
        };
        share_b
            .total_cmp(share_a)
            .then_with(|| first_with_reply(a).cmp(&first_with_reply(b)))
    }

    /// The indexes of the paths in the order to learn them.
    pub(crate) fn in_learning_order(&self) -> Vec<usize> {
        let mut waiting = self.in_tree_order();
        let mut order: Vec<usize> = vec![];
        while !waiting.is_empty() {
            let mut next = 0;
            for candidate in 1..waiting.len() {
                let is_more_common = self.first_new_reply(waiting[candidate], &order)
                    > self.first_new_reply(waiting[next], &order);
                if is_more_common {
                    next = candidate;
                }
            }
            order.push(waiting.remove(next));
        }
        order
    }

    /// How often the player meets the first reply in a path that no path in
    /// `learned` answers.
    fn first_new_reply(&self, index: usize, learned: &[usize]) -> f64 {
        let known = learned.iter().map(|&other| self.shared_moves(index, other));
        let shares = self.branches[index].shares.iter();
        shares
            .take(known.max().map_or(0, |known| known + 1))
            .product()
    }

    /// How many moves two paths have in common from the start.
    fn shared_moves(&self, a: usize, b: usize) -> usize {
        let (a, b) = (&self.branches[a].moves, &self.branches[b].moves);
        a.iter().zip(b).take_while(|(a, b)| a == b).count()
    }
}
