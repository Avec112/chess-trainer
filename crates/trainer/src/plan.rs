//! How much of each Opening the player learns, and what comes next.

use serde::{Deserialize, Serialize};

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
