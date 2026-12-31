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
