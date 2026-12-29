//! All Openings for one Side as one tree of moves.

use std::collections::HashMap;

use cozy_chess::Board;
use serde::Serialize;

use crate::{
    Level, Opening, Position, Side,
    frequencies::{Frequencies, moves_key},
};

/// A move in the tree. The first node is the starting position.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MoveNode {
    /// Explained as in the first Opening with the move.
    pub position: Position,
    /// The index of the node before. `None` for the starting position.
    pub parent: Option<usize>,
    /// Indexes of the moves that can follow.
    pub children: Vec<usize>,
    /// The ids of the Openings that go through it.
    pub openings: Vec<String>,
    /// How often, from 0 to 1, the move is played. Without the Levels where it
    /// is not known.
    pub shares: HashMap<Level, f64>,
}

impl MoveNode {
    fn new(position: Position, parent: Option<usize>) -> Self {
        Self {
            position,
            parent,
            children: vec![],
            openings: vec![],
            shares: HashMap::new(),
        }
    }

    fn san(&self) -> &str {
        let last_move = self.position.last_move.as_ref();
        last_move.map_or("", |last_move| &last_move.san)
    }
}

/// Merges by the moves played, so the same position reached by other moves
/// stays apart.
pub(crate) fn opening_tree(
    openings: &[Opening],
    frequencies: &Frequencies,
    side: Side,
) -> Vec<MoveNode> {
    let mut tree = vec![MoveNode::new(Position::new(&Board::default(), None), None)];
    for opening in openings.iter().filter(|opening| opening.side == side) {
        // Nodes of the Opening left to visit, with their index in the whole
        // tree and the moves that lead there.
        let mut waiting = vec![(0, 0, vec![])];
        while let Some((node, index, moves)) = waiting.pop() {
            tree[index].openings.push(opening.id.clone());
            let key = moves_key(&moves);
            for &child in &opening.tree[node].children {
                let san = opening.san(child);
                let mut known = tree[index].children.iter().copied();
                let next = known.find(|&known| tree[known].san() == san);
                let next = next.unwrap_or_else(|| {
                    let mut added =
                        MoveNode::new(opening.tree[child].position.clone(), Some(index));
                    let share = |level| Some((level, frequencies.share(level, &key, san)?));
                    added.shares = Level::ALL.into_iter().filter_map(share).collect();
                    tree.push(added);
                    let next = tree.len() - 1;
                    tree[index].children.push(next);
                    next
                });
                let mut moves = moves.clone();
                moves.push(san);
                waiting.push((child, next, moves));
            }
        }
    }
    tree
}
