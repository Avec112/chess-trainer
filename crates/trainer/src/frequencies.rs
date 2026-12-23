//! How strong the player's opponents are, and what they usually play.

use serde::{Deserialize, Serialize};

/// The strength of the opponents the player expects, as a range of Lichess
/// ratings.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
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
    const ALL: [Self; 3] = [Self::Beginner, Self::Improving, Self::Experienced];

    /// The name it is stored under, the same as in files and in the UI.
    pub(crate) fn name(self) -> &'static str {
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
