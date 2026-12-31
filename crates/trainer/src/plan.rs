//! How many Lines of each Opening the player learns, and what comes next.

use std::{cmp::Reverse, collections::HashMap};

use serde::{Deserialize, Serialize};

use crate::{
    Level, Line, Opening, course::Course, frequencies::Frequencies, guidance::is_for_later,
    order::Branches,
};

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

/// How many Lines the app suggests in each Opening, or in each place in the
/// course. Every Line is learned to its end, where its idea is complete.
fn most_lines(amount: Amount, level: Level) -> usize {
    let level = match amount {
        Amount::FollowLevel => level,
        Amount::ALittle => Level::Beginner,
        Amount::More => Level::Improving,
        Amount::Everything => Level::Experienced,
    };
    match level {
        Level::Beginner => 5,
        Level::Improving => 10,
        Level::Experienced => usize::MAX,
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
    register: &'a [Opening],
    course: Course,
    level: Level,
    most_lines: usize,
    frequencies: &'a Frequencies,
    /// The ids of the Learned Lines, and how far they are learned. `None` means
    /// to the end.
    learned: HashMap<String, Option<usize>>,
}

/// A Line with the Opening it is in.
#[derive(Clone, Copy)]
pub(crate) struct LineIn<'a> {
    opening: &'a Opening,
    pub(crate) line: &'a Line,
}

impl<'a> Plan<'a> {
    pub(crate) fn new(
        register: &'a [Opening],
        course: Course,
        amount: Amount,
        level: Level,
        frequencies: &'a Frequencies,
        learned: HashMap<String, Option<usize>>,
    ) -> Self {
        Self {
            register,
            course,
            level,
            most_lines: most_lines(amount, level),
            frequencies,
            learned,
        }
    }

    /// Whether the player has learned any Line in an Opening.
    pub(crate) fn is_started(&self, opening: &Opening) -> bool {
        let mut lines = opening.lines.iter();
        lines.any(|line| self.learned_to(line).is_some())
    }

    /// All Openings by group, the most played at the Level first. Answers to
    /// particular moves come after the others in their group.
    pub(crate) fn page_order(&self) -> Vec<&'a Opening> {
        let mut openings: Vec<_> = self.register.iter().collect();
        openings.sort_by_cached_key(|opening| {
            let games = self.frequencies.games_reaching(self.level, opening);
            (opening.group, opening.answers.is_some(), Reverse(games))
        });
        openings
    }

    pub(crate) fn is_in_course(&self, opening: &Opening) -> bool {
        self.course.number(&opening.id).is_some()
    }

    /// Whether an Opening is left for later: it is for a higher Level, and the
    /// player has neither started it nor has it in the course.
    pub(crate) fn is_folded(&self, opening: &Opening) -> bool {
        is_for_later(opening, self.level)
            && !self.is_in_course(opening)
            && !self.is_started(opening)
    }

    /// How many Lines the app suggests in an Opening, and how many of those are
    /// learned. Others the player has learned do not count.
    pub(crate) fn suggested(&self, opening: &'a Opening) -> (usize, usize) {
        let lines = self.in_learning_order(&self.place_of(opening)).into_iter();
        let suggested = lines
            .take(self.most_lines)
            .filter(|l| l.opening.id == opening.id);
        suggested.fold((0, 0), |(all, learned), l| {
            let is_learned = self.learned_to(l.line).is_some();
            (all + 1, learned + usize::from(is_learned))
        })
    }

    /// How far a Learned Line is learned, and so how far it is practised.
    pub(crate) fn learned_to(&self, line: &Line) -> Option<usize> {
        let step = *self.learned.get(&line.id)?;
        Some(step.map_or(line.end(), |step| step.min(line.end())))
    }

    /// Whether a Learned Line has more to learn, since it has become longer.
    pub(crate) fn has_rest(&self, line: &Line) -> bool {
        self.learned_to(line).is_some_and(|step| step < line.end())
    }

    /// Whether a Line is learned to its end.
    fn is_finished(&self, line: &Line) -> bool {
        self.learned_to(line).is_some_and(|step| step >= line.end())
    }

    /// The Lines in Openings that are learned side by side, in the order to
    /// learn them.
    fn in_learning_order(&self, openings: &[&'a Opening]) -> Vec<LineIn<'a>> {
        let lines: Vec<_> = openings
            .iter()
            .flat_map(|&opening| {
                opening
                    .lines
                    .iter()
                    .map(move |line| LineIn { opening, line })
            })
            .collect();
        let paths: Vec<_> = lines
            .iter()
            .map(|l| (l.opening, &l.line.path[..]))
            .collect();
        let order = Branches::new(&paths, self.frequencies, self.level).in_learning_order();
        order.into_iter().map(|index| lines[index]).collect()
    }

    /// The first Lines to learn in Openings that share a place in the course, as
    /// many as the app suggests, and any others the player has started on.
    fn suggested_lines(&self, openings: &[&'a Opening]) -> impl Iterator<Item = LineIn<'a>> {
        let lines = self.in_learning_order(openings).into_iter().enumerate();
        lines
            .filter(|(index, l)| *index < self.most_lines || self.learned_to(l.line).is_some())
            .map(|(_, line)| line)
    }

    /// An Opening with those that share its place in the course.
    fn place_of(&self, opening: &'a Opening) -> Vec<&'a Opening> {
        let mut places = self.course.places(self.register);
        let place = places.find(|place| place.iter().any(|other| other.id == opening.id));
        place.unwrap_or_else(|| vec![opening])
    }

    /// The ids of all Lines in an Opening, in the order that `next_line`
    /// suggests them.
    pub(crate) fn learning_order(&self, opening: &'a Opening) -> Vec<&'a str> {
        let lines = self.in_learning_order(&self.place_of(opening));
        lines
            .into_iter()
            .filter(|l| l.opening.id == opening.id)
            .map(|l| &l.line.id[..])
            .collect()
    }

    /// What to learn next in an Opening, if the app suggests more of it.
    pub(crate) fn next_line(&self, opening: &'a Opening) -> Option<LineToLearn> {
        self.suggested_lines(&self.place_of(opening))
            .filter(|l| l.opening.id == opening.id)
            .find(|l| !self.is_finished(l.line))
            .map(|line| self.to_learn(line))
    }

    /// The first Line to learn in an Opening, whether or not the app suggests it.
    pub(crate) fn first_line(&self, opening: &'a Opening) -> &'a Line {
        self.in_learning_order(&[opening])[0].line
    }

    fn to_learn(&self, LineIn { opening, line }: LineIn) -> LineToLearn {
        LineToLearn {
            opening: opening.id.clone(),
            opening_name: opening.name.clone(),
            line: line.id.clone(),
            name: line.name.clone(),
            is_rest: self.has_rest(line),
        }
    }

    /// What the player should learn next. The places in the course take turns:
    /// the one with the fewest finished Lines comes first. After the course, an
    /// Opening the player has started on is preferred, and then those that suit
    /// the Level. Never a Line of the Openings in `without`.
    pub(crate) fn line_to_learn_without(&self, without: &[&str]) -> Option<LineToLearn> {
        let is_wanted = |opening: &Opening| !without.contains(&&opening.id[..]);
        let in_place = |place: Vec<&'a Opening>| {
            let lines = self.suggested_lines(&place);
            let (finished, unfinished): (Vec<_>, Vec<_>) =
                lines.partition(|l| self.is_finished(l.line));
            let next = unfinished.into_iter().find(|l| is_wanted(l.opening))?;
            Some((finished.len(), self.to_learn(next)))
        };
        self.course
            .places(self.register)
            .filter_map(in_place)
            .min_by_key(|&(finished, _)| finished)
            .map(|(_, line)| line)
            .or_else(|| {
                let mut openings = self.page_order();
                openings.sort_by_key(|o| (!self.is_started(o), is_for_later(o, self.level)));
                let mut openings = openings.into_iter().filter(|&o| is_wanted(o));
                openings.find_map(|o| self.next_line(o))
            })
    }
}
