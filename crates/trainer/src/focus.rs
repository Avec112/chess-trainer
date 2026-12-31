//! What the player focuses on, and what is turned down.

use serde::{Deserialize, Serialize};

use crate::{Motif, TrainedIn};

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

/// The Focus as Today shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Focus {
    pub chosen: Vec<InFocus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct InFocus {
    pub what: TrainedIn,
    /// Lines learned of those the Amount suggests, or Exercises solved of all at
    /// the Level.
    pub done: usize,
    pub of: usize,
    pub next: TrainNext,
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
