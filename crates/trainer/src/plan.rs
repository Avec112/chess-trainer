//! How much of each Opening the player learns, and what comes next.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{Level, Line, Opening, frequencies::Frequencies};

/// How much the player wants to learn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Amount {
    /// As much as suits the player's Level.
    #[default]
    FollowLevel,
    ALittle,
    More,
    Everything,
}

impl Amount {
    const ALL: [Self; 4] = [
        Self::FollowLevel,
        Self::ALittle,
        Self::More,
        Self::Everything,
    ];

    /// The name it is stored under, the same as in the UI.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::FollowLevel => "follow-level",
            Self::ALittle => "a-little",
            Self::More => "more",
            Self::Everything => "everything",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|amount| amount.name() == name)
    }
}

/// How much of an Opening the app asks the player to learn.
#[derive(Clone, Copy)]
struct Limits {
    /// The longest Line, in moves by White and Black.
    steps: usize,
}

impl Limits {
    fn new(amount: Amount, level: Level) -> Self {
        let level = match amount {
            Amount::FollowLevel => level,
            Amount::ALittle => Level::Beginner,
            Amount::More => Level::Improving,
            Amount::Everything => Level::Experienced,
        };
        let steps = match level {
            Level::Beginner => 8,
            Level::Improving => 10,
            Level::Experienced => usize::MAX,
        };
        Self { steps }
    }
}

/// What the player has learned so far, and how much there is to learn with the
/// present settings.
pub(crate) struct Plan<'a> {
    level: Level,
    limits: Limits,
    frequencies: &'a Frequencies,
    /// The ids of the Learned Lines, and how far they are learned. `None` means
    /// to the end.
    learned: HashMap<String, Option<usize>>,
}

/// Lines in an Opening that are equal as far as the player is asked to learn
/// them. They count as one.
pub(crate) struct DistinctLine<'a> {
    /// The most common one first.
    pub(crate) lines: Vec<&'a Line>,
    /// The part they share, up to where the player is asked to learn them.
    path: &'a [usize],
}

impl<'a> Plan<'a> {
    pub(crate) fn new(
        amount: Amount,
        level: Level,
        frequencies: &'a Frequencies,
        learned: HashMap<String, Option<usize>>,
    ) -> Self {
        Self {
            level,
            limits: Limits::new(amount, level),
            frequencies,
            learned,
        }
    }

    /// How far a Learned Line is learned, and so how far it is practised.
    pub(crate) fn learned_to(&self, line: &Line) -> Option<usize> {
        let step = *self.learned.get(&line.id)?;
        Some(step.map_or(line.end(), |step| step.min(line.end())))
    }

    /// How far Learn goes. A Line that is already learned further than the
    /// present limit is not cut, since Practice asks for all of it.
    pub(crate) fn learn_end(&self, opening: &Opening, line: &Line) -> usize {
        let end = self.path(opening, line).len() - 1;
        end.max(self.learned_to(line).unwrap_or(0))
    }

    /// The Learned Line to practise when the player asks for `line`: usually
    /// the Line itself. If only a Line that is equal to it is learned, there is
    /// nothing new in this one, so it is that one instead.
    pub(crate) fn learned_as(&self, opening: &'a Opening, line: &'a Line) -> Option<&'a Line> {
        if self.learned_to(line).is_some() {
            return Some(line);
        }
        let path = self.path(opening, line);
        let distinct = self.distinct_lines(opening).into_iter();
        let equal = distinct.filter(|distinct| distinct.path == path);
        equal
            .flat_map(|distinct| distinct.lines)
            .find(|equal| self.learned_to(equal).is_some_and(|step| step < path.len()))
    }

    /// The different Lines in an Opening, the most common one first.
    pub(crate) fn distinct_lines(&self, opening: &'a Opening) -> Vec<DistinctLine<'a>> {
        let share = |path: &[usize]| {
            let missing = 0.0;
            self.frequencies
                .line_share(self.level, opening, path, missing)
        };
        let mut lines: Vec<_> = opening.lines.iter().collect();
        lines.sort_by(|a, b| share(&b.path).total_cmp(&share(&a.path)));
        let mut distinct: Vec<DistinctLine> = vec![];
        for line in lines {
            let path = self.path(opening, line);
            match distinct.iter_mut().find(|distinct| distinct.path == path) {
                Some(equal) => equal.lines.push(line),
                None => distinct.push(DistinctLine {
                    lines: vec![line],
                    path,
                }),
            }
        }
        distinct.sort_by(|a, b| share(b.path).total_cmp(&share(a.path)));
        distinct
    }

    /// Whether any of the equal Lines is learned, also if it now has a rest.
    pub(crate) fn is_learned(&self, distinct: &DistinctLine) -> bool {
        let mut lines = distinct.lines.iter();
        lines.any(|line| self.learned_to(line).is_some())
    }

    /// The part of a Line within the limit. It ends on the player's move, as
    /// every Line does.
    fn path(&self, opening: &Opening, line: &'a Line) -> &'a [usize] {
        let mut end = line.end().min(self.limits.steps);
        if !opening.side.plays_after(end - 1) {
            end -= 1;
        }
        &line.path[..=end]
    }
}
