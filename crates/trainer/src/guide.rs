//! What to show next to the opponent's replies in an Opening.

use std::cmp::Ordering;

use serde::Serialize;

use crate::{
    Level, Line, Opening,
    frequencies::{Frequencies, moves_key},
    plan::Plan,
};

/// How to show the moves of an Opening to a player at one Level.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Guide {
    /// Every opponent reply in the tree. Replies to the same position are in
    /// display order.
    pub replies: Vec<Reply>,
    /// All Lines, in the order the tree shows them.
    pub lines: Vec<LineGuide>,
    /// The indexes in the tree of the moves that come after the end of every
    /// Line, as far as the player is asked to learn them.
    pub later_moves: Vec<usize>,
}

/// What the player has done with a Line. A Line that is equal to a learned one,
/// as far as the player is asked to learn it, is learned too.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineGuide {
    pub id: String,
    pub learned: bool,
    pub due: bool,
    /// Whether the player has learned the first part, and may now learn more.
    pub has_rest: bool,
}

impl LineGuide {
    /// `due` are the ids of all Due Lines.
    fn new(opening: &Opening, line: &Line, plan: &Plan, due: &[String]) -> Self {
        let learned = plan.learned_as(opening, line);
        Self {
            id: line.id.clone(),
            learned: learned.is_some(),
            due: learned.is_some_and(|line| due.contains(&line.id)),
            has_rest: learned.is_some_and(|line| plan.has_rest(opening, line)),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Reply {
    /// The index in the tree.
    pub node: usize,
    /// Whether to tell a beginner that no other reply is played more often.
    pub most_common: bool,
    /// How many of 100 opponents play it. `None` for a beginner, and when too
    /// few games are counted.
    pub percent: Option<u32>,
}

impl Guide {
    /// `due` are the ids of all Due Lines.
    pub(crate) fn new(
        opening: &Opening,
        frequencies: &Frequencies,
        level: Level,
        plan: &Plan,
        due: &[String],
    ) -> Self {
        let mut is_later = vec![true; opening.tree.len()];
        for line in &opening.lines {
            for &node in &line.path[..=plan.learn_end(opening, line)] {
                is_later[node] = false;
            }
        }
        let mut guide = Self {
            replies: vec![],
            lines: vec![],
            later_moves: (0..is_later.len()).filter(|&node| is_later[node]).collect(),
        };
        // Positions left to visit, the next one last, with the moves before them.
        let mut waiting = vec![(0, vec![])];
        while let Some((node, moves)) = waiting.pop() {
            let mut children = opening.tree[node].children.clone();
            if children.is_empty() {
                let line = opening
                    .lines
                    .iter()
                    .find(|line| line.path.last() == Some(&node));
                guide
                    .lines
                    .extend(line.map(|line| LineGuide::new(opening, line, plan, due)));
            } else if !opening.side.plays_after(moves.len()) {
                let key = moves_key(&moves);
                let share = |node: usize| frequencies.share(level, &key, opening.san(node));
                // The sort is stable and `None` is less than any number, so
                // replies without a number come last in the order of the file.
                children.sort_by(|&a, &b| {
                    let order = share(b).partial_cmp(&share(a));
                    order.unwrap_or(Ordering::Equal)
                });
                let highest = frequencies.highest_share(level, &key);
                let is_choice = children.len() > 1;
                let replies = children.iter().enumerate().map(|(index, &node)| {
                    let share = share(node);
                    let is_first = index == 0 && share.is_some() && share == highest;
                    let percent = share.map(|share| (100.0 * share).round() as u32);
                    match level {
                        Level::Beginner => Reply {
                            node,
                            most_common: is_choice && is_first,
                            percent: None,
                        },
                        Level::Improving | Level::Experienced => Reply {
                            node,
                            most_common: false,
                            percent,
                        },
                    }
                });
                guide.replies.extend(replies);
            }
            for child in children.into_iter().rev() {
                let mut moves = moves.clone();
                moves.push(opening.san(child));
                waiting.push((child, moves));
            }
        }
        guide
    }
}
