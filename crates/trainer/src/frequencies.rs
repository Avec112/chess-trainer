//! How strong the player's opponents are, and what they usually play.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{ContentError, Opening};

/// With fewer games than this, a position has no numbers.
const FEWEST_GAMES: u32 = 100;

/// The strength of the opponents the player expects, as a range of Lichess
/// ratings. A stronger Level is greater.
#[derive(
    Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Default, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    /// 600 to 1099.
    #[default]
    Beginner,
    /// 1100 to 1499.
    Improving,
    /// 1500 to 1999.
    Experienced,
}

impl Level {
    pub const ALL: [Self; 3] = [Self::Beginner, Self::Improving, Self::Experienced];

    /// The name it is stored under, the same as in files and in the UI.
    pub fn name(self) -> &'static str {
        match self {
            Self::Beginner => "beginner",
            Self::Improving => "improving",
            Self::Experienced => "experienced",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|level| level.name() == name)
    }
}

/// What opponents play in the positions of the Openings, as counted by the
/// maintainer's tool. The file also tells where the numbers come from, for
/// people who read it.
#[derive(Default, Deserialize)]
pub(crate) struct Frequencies {
    /// The keys are from `moves_key`.
    positions: HashMap<String, HashMap<Level, Count>>,
}

#[derive(Deserialize)]
struct Count {
    games: u32,
    /// How many times each move was played, without check and mate signs.
    moves: HashMap<String, u32>,
}

impl Frequencies {
    pub(crate) fn read(file: &str) -> Result<Self, ContentError> {
        Ok(toml::from_str(file)?)
    }

    /// The part of the games, from 0 to 1, where the opponent plays `san` in
    /// this position. `None` if it is not known.
    pub(crate) fn share(&self, level: Level, moves_before: &str, san: &str) -> Option<f64> {
        let count = self.count(level, moves_before)?;
        count.moves.get(plain(san)).map(|&times| count.share(times))
    }

    /// The share of the most common move, whether or not it is in a Line.
    pub(crate) fn highest_share(&self, level: Level, moves_before: &str) -> Option<f64> {
        let count = self.count(level, moves_before)?;
        count.moves.values().max().map(|&times| count.share(times))
    }

    /// The same as `share`, but a move that is not among the numbers of its position is
    /// taken to be rare. That happens until a new Line is counted. `None` if
    /// nothing is known about the position.
    pub(crate) fn reply_share(&self, level: Level, moves_before: &str, san: &str) -> Option<f64> {
        self.count(level, moves_before)?;
        Some(self.share(level, moves_before, san).unwrap_or(0.0))
    }

    /// How often, from 0 to 1, the player meets this path from the start rather
    /// than another one in the Opening. Only replies where the Lines part count:
    /// the others say nothing about which Line it is, and would make a long Line
    /// look rare. A reply without a number does not count against its Line.
    pub(crate) fn line_share(&self, level: Level, opening: &Opening, path: &[usize]) -> f64 {
        let moves: Vec<_> = path[1..].iter().map(|&node| opening.san(node)).collect();
        (0..moves.len())
            .filter(|&step| opening.tree[path[step]].children.len() > 1)
            .filter_map(|step| self.share(level, &moves_key(&moves[..step]), moves[step]))
            .product()
    }

    /// How many of the counted games reach the Opening's typical position. 0 if
    /// it is not known.
    pub(crate) fn games_reaching(&self, level: Level, opening: &Opening) -> u32 {
        let path = &opening.lines[0].path[1..=opening.shows];
        let moves: Vec<_> = path.iter().map(|&node| opening.san(node)).collect();
        let count = |moves: &[&str]| self.positions.get(&moves_key(moves))?.get(&level);
        // Only positions where the opponent is to move are counted.
        if !opening.side.plays_after(moves.len()) {
            return count(&moves).map_or(0, |count| count.games);
        }
        let (last, before) = moves.split_last().expect("shows is at least 1");
        let times = count(before).and_then(|count| count.moves.get(plain(last)));
        times.copied().unwrap_or(0)
    }

    fn count(&self, level: Level, moves_before: &str) -> Option<&Count> {
        let count = self.positions.get(moves_before)?.get(&level)?;
        (count.games >= FEWEST_GAMES).then_some(count)
    }
}

impl Count {
    fn share(&self, times: u32) -> f64 {
        f64::from(times) / f64::from(self.games)
    }
}

/// Identifies a position in `frequencies.toml` by the moves that lead to it
/// from the start, without check and mate signs.
pub fn moves_key(moves: &[&str]) -> String {
    let moves: Vec<_> = moves.iter().map(|san| plain(san)).collect();
    moves.join(" ")
}

/// A move without its check or mate sign.
fn plain(san: &str) -> &str {
    san.trim_end_matches(['+', '#'])
}
