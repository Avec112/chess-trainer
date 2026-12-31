//! What the player focuses on, and what is turned down.

use serde::{Deserialize, Serialize};

use crate::{
    Advice, Gain, Motif, OpeningInGames, Share, ShownGames, TrainedIn, dashboard::EXERCISES,
    games::FEWEST_FOR_ADVICE,
};

/// What the player can choose.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum FocusItem {
    Opening { id: String },
    Motif { motif: Motif },
}

/// In the order chosen or turned down. Openings the app does not have are left
/// out.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FocusChoices {
    pub chosen: Vec<TrainedIn>,
    pub turned_down: Vec<TrainedIn>,
}

pub const MOST_CHOSEN: usize = 3;

const MOST_RECOMMENDED: usize = 2;
const MOST_WHEN_NONE_CHOSEN: usize = 3;

/// A Motif is weak when a smaller share is right on the first try.
const WEAK_PERCENT: u32 = 70;

/// The Focus as Today shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Focus {
    pub chosen: Vec<InFocus>,
    /// At most two, or three when nothing is chosen. The first matters most.
    pub recommended: Vec<Recommended>,
    /// Until the shown Account and Speed have enough games to steer this. Also
    /// without an Account.
    pub games_needed: Option<GamesNeeded>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct GamesNeeded {
    pub have: usize,
    pub need: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Recommended {
    pub what: TrainedIn,
    pub next: TrainNext,
    pub reason: Reason,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Reason {
    /// The player often leaves the Lines of the Opening first.
    LeftTheLines {
        left: usize,
        games: usize,
        /// Whether only games since the player began to train are counted.
        since_began: bool,
    },
    /// It returns in Turning Points.
    ComesBack {
        gain: Gain,
        /// Whether the player missed it. If not, they allowed it.
        missed: bool,
        games: usize,
        of_games: usize,
    },
    /// Of the latest Exercises with the Motif.
    RightFirstTime {
        right: u32,
        of: u32,
    },
    Course,
    /// After the course.
    NextOpening,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InFocus {
    pub what: TrainedIn,
    /// Lines learned of those the Amount suggests, or Exercises solved of all at
    /// the Level.
    pub done: usize,
    pub of: usize,
    pub next: TrainNext,
    /// What the games or the training say about it now, as when it is
    /// recommended.
    pub reason: Option<Reason>,
}

/// What the button of something in Focus does.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum TrainNext {
    Learn {
        line_id: String,
    },
    Practice,
    Exercises {
        is_started: bool,
    },
    /// Nothing to ask before then.
    Returns {
        in_days: u32,
    },
    NoExercises,
}

/// Something to recommend, and why.
pub(crate) type Reasoned = (TrainedIn, Reason);

impl GamesNeeded {
    pub(crate) fn new(shown: Option<&ShownGames>) -> Option<Self> {
        let have = shown.map_or(0, |shown| shown.all.games);
        let need = FEWEST_FOR_ADVICE as usize;
        (have < need).then_some(Self { have, need })
    }
}

/// The Openings in the app whose Lines the player often leaves. `openings` are
/// all in the games that the charts of `shown` start with, the most played first.
pub(crate) fn often_left(shown: Option<&ShownGames>, openings: &[OpeningInGames]) -> Vec<Reasoned> {
    let Some(shown) = shown.filter(|_| GamesNeeded::new(shown).is_none()) else {
        return vec![];
    };
    let often_left = openings.iter().filter(|it| it.is_often_left());
    let reasoned = |it: &OpeningInGames| {
        let what = TrainedIn::Opening {
            id: it.id.clone()?,
            name: it.name.clone(),
            side: it.side,
        };
        let reason = Reason::LeftTheLines {
            left: it.left_by_player as usize,
            games: it.games as usize,
            since_began: shown.since.is_some(),
        };
        Some((what, reason))
    };
    often_left.filter_map(reasoned).collect()
}

pub(crate) fn comes_back(advice: Advice) -> Reasoned {
    let reason = Reason::ComesBack {
        gain: advice.gain,
        missed: advice.missed,
        games: advice.games,
        of_games: advice.of_games,
    };
    let motif = advice.train;
    (TrainedIn::Motif { motif }, reason)
}

/// The Motifs with enough Exercises tried: those that are weak, and the others.
/// The lowest share comes first, and equal ones keep their order.
pub(crate) fn by_share(first_tries: &[(Motif, Vec<bool>)]) -> (Vec<Reasoned>, Vec<Reasoned>) {
    let shares = first_tries.iter().filter_map(|&(motif, ref tries)| {
        let latest = tries.last_chunk::<EXERCISES>()?;
        Some((motif, Share::new(latest)))
    });
    let mut shares: Vec<_> = shares.collect();
    shares.sort_by_key(|(_, share)| share.right);
    let (weak, others): (Vec<_>, Vec<_>) = shares
        .into_iter()
        .partition(|(_, share)| share.right * 100 < WEAK_PERCENT * share.of);
    let reasoned = |(motif, Share { right, of })| {
        let reason = Reason::RightFirstTime { right, of };
        (TrainedIn::Motif { motif }, reason)
    };
    (
        weak.into_iter().map(reasoned).collect(),
        others.into_iter().map(reasoned).collect(),
    )
}

/// One of each kind before a second of any. `next_line` finds the Opening of the
/// next Line to learn, never one of the ids it is given.
pub(crate) fn recommend(
    choices: &FocusChoices,
    often_left: Vec<Reasoned>,
    comes_back: Vec<Reasoned>,
    (weak, others): (Vec<Reasoned>, Vec<Reasoned>),
    next_line: impl FnOnce(&[&str]) -> Option<Reasoned>,
) -> Vec<Reasoned> {
    let decided = || choices.chosen.iter().chain(&choices.turned_down);
    let mut recommended: Vec<Reasoned> = vec![];
    // The next of a rule that is not decided on or recommended already.
    let add = |recommended: &mut Vec<Reasoned>, rule: &mut std::vec::IntoIter<Reasoned>| {
        let next = rule.find(|(what, _)| {
            let mut known = decided().chain(recommended.iter().map(|(what, _)| what));
            known.all(|it| it != what)
        });
        recommended.extend(next);
    };

    let mut rules = [often_left, comes_back, weak].map(Vec::into_iter);
    for rule in &mut rules {
        add(&mut recommended, rule);
    }
    let is_motif = |(what, _): &Reasoned| matches!(what, TrainedIn::Motif { .. });
    if !recommended.iter().any(is_motif) {
        add(&mut recommended, &mut others.into_iter());
    }
    let without = decided().chain(recommended.iter().map(|(what, _)| what));
    let without: Vec<_> = without.filter_map(TrainedIn::opening_id).collect();
    let from_course = next_line(&without);
    recommended.extend(from_course);
    for rule in &mut rules {
        add(&mut recommended, rule);
    }

    recommended.truncate(if choices.chosen.is_empty() {
        MOST_WHEN_NONE_CHOSEN
    } else {
        MOST_RECOMMENDED
    });
    recommended
}
