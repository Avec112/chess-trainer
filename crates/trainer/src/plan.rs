//! How much of each Opening the player learns, and what comes next.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{Level, Line, Opening, course::Course, frequencies::Frequencies};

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
    /// How many different Lines the app suggests in each Opening.
    lines: usize,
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
        let (lines, steps) = match level {
            Level::Beginner => (5, 8),
            Level::Improving => (10, 10),
            Level::Experienced => (usize::MAX, usize::MAX),
        };
        Self { lines, steps }
    }
}

/// A Line the app suggests to learn.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineToLearn {
    /// The id of the Opening.
    pub opening: String,
    /// Lines in different Openings may have the same name.
    pub opening_name: String,
    /// The id of the Line.
    pub line: String,
    pub name: String,
    /// Whether the player has learned the first part of the Line already.
    pub is_rest: bool,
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

    /// Whether a Learned Line has more to learn within the present limit.
    pub(crate) fn has_rest(&self, opening: &Opening, line: &Line) -> bool {
        self.learned_to(line)
            .is_some_and(|step| step < self.learn_end(opening, line))
    }

    /// The Learned Line to practise when the player asks for `line`: usually
    /// the Line itself. If only a Line that is equal to it is learned, there is
    /// nothing new in this one, so it is that one instead.
    pub(crate) fn learned_as(&self, opening: &'a Opening, line: &'a Line) -> Option<&'a Line> {
        if self.learned_to(line).is_some() {
            return Some(line);
        }
        let end = self.path(opening, line).len() - 1;
        // Lines may part within what is learned, even if they do not part
        // within the limit.
        let is_equal = |other: &Line, learned_to: usize| {
            let shared = line.path.get(..=learned_to.max(end));
            shared.is_some_and(|shared| other.path.starts_with(shared))
        };
        let distinct = self.distinct_lines(opening).into_iter();
        distinct.flat_map(|distinct| distinct.lines).find(|other| {
            self.learned_to(other)
                .is_some_and(|learned_to| is_equal(other, learned_to))
        })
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

    /// Whether any of the equal Lines is learned as far as the limit.
    fn is_finished(&self, distinct: &DistinctLine) -> bool {
        distinct.lines.iter().any(|line| {
            self.learned_to(line)
                .is_some_and(|step| step >= distinct.path.len() - 1)
        })
    }

    /// The most common Lines of an Opening, as many as the app suggests, and
    /// any others the player has started on.
    fn suggested_lines(&self, opening: &'a Opening) -> impl Iterator<Item = DistinctLine<'a>> {
        let lines = self.distinct_lines(opening).into_iter().enumerate();
        lines
            .filter(|(index, line)| *index < self.limits.lines || self.is_learned(line))
            .map(|(_, line)| line)
    }

    /// The most common Line in an Opening that has something left to learn.
    pub(crate) fn next_line(&self, opening: &Opening) -> Option<LineToLearn> {
        let next = self
            .suggested_lines(opening)
            .find(|line| !self.is_finished(line))?;
        let mut lines = next.lines.iter();
        let started = lines.find(|line| self.learned_to(line).is_some());
        let line = started.unwrap_or(&next.lines[0]);
        Some(LineToLearn {
            opening: opening.id.clone(),
            opening_name: opening.name.clone(),
            line: line.id.clone(),
            name: line.name.clone(),
            is_rest: started.is_some(),
        })
    }

    /// What the player should learn next. The Openings in the course take
    /// turns: the one with the fewest finished Lines comes first. After the
    /// course, an Opening the player has started on is preferred.
    pub(crate) fn line_to_learn(
        &self,
        register: &[Opening],
        course: &Course,
    ) -> Option<LineToLearn> {
        let finished = |opening: &Opening| {
            let lines = self.suggested_lines(opening);
            lines.filter(|line| self.is_finished(line)).count()
        };
        let is_started = |opening: &&Opening| {
            let mut lines = opening.lines.iter();
            lines.any(|line| self.learned_to(line).is_some())
        };
        course
            .openings(register)
            .filter_map(|opening| Some((finished(opening), self.next_line(opening)?)))
            .min_by_key(|&(finished, _)| finished)
            .map(|(_, line)| line)
            .or_else(|| {
                let mut started = register.iter().filter(is_started);
                started.find_map(|opening| self.next_line(opening))
            })
            .or_else(|| register.iter().find_map(|opening| self.next_line(opening)))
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
