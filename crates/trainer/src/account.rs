//! What the player's Accounts on chess sites say about their Level.

use serde::{Deserialize, Deserializer, Serialize, de::Error};

use crate::Level;

/// A site where the player may have Accounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Site {
    Lichess,
    ChessCom,
}

impl Site {
    /// The name it is stored under, the same as in the UI.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Lichess => "lichess",
            Self::ChessCom => "chess-com",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        [Self::Lichess, Self::ChessCom]
            .into_iter()
            .find(|site| site.name() == name)
    }
}

/// A name the player uses on a site.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    site: Site,
    username: String,
}

impl Account {
    /// `None` if no site allows the username. It becomes part of an address, so
    /// nothing else may get through.
    pub fn new(site: Site, username: &str) -> Option<Self> {
        let username = username.trim();
        let is_allowed = (2..=30).contains(&username.len())
            && username
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-'));
        is_allowed.then(|| Self {
            site,
            username: username.to_owned(),
        })
    }

    pub fn site(&self) -> Site {
        self.site
    }

    pub fn username(&self) -> &str {
        &self.username
    }
}

impl<'de> Deserialize<'de> for Account {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        struct Unchecked {
            site: Site,
            username: String,
        }
        let Unchecked { site, username } = Unchecked::deserialize(deserializer)?;
        Self::new(site, &username).ok_or_else(|| D::Error::custom("no site allows the username"))
    }
}

/// How long the players have to think.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Speed {
    Bullet,
    Blitz,
    Rapid,
    Classical,
    Daily,
}

impl Speed {
    pub const ALL: [Self; 5] = [
        Self::Bullet,
        Self::Blitz,
        Self::Rapid,
        Self::Classical,
        Self::Daily,
    ];

    /// The name it is stored under, the same as in the UI.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bullet => "bullet",
            Self::Blitz => "blitz",
            Self::Rapid => "rapid",
            Self::Classical => "classical",
            Self::Daily => "daily",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|speed| speed.name() == name)
    }
}

/// The highest deviation of a rating that is certain. Lichess draws the line at
/// the same place.
const HIGHEST_CERTAIN_DEVIATION: u32 = 110;

/// A rating as the site gives it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rating {
    pub speed: Speed,
    pub value: u32,
    /// How far off the rating may be. Falls with games and rises with time.
    /// Chess.com leaves it out for some ratings.
    pub deviation: Option<u32>,
    pub games: u32,
}

impl Rating {
    /// The rating behind the most games. `None` if there are no games.
    pub fn most_played(ratings: impl IntoIterator<Item = Self>) -> Option<Self> {
        ratings
            .into_iter()
            .filter(|rating| rating.games > 0)
            .max_by_key(|rating| rating.games)
    }

    /// The limits for Chess.com are rounded from the tables by ChessGoals. The
    /// UI shows them in a table.
    pub fn level(&self, site: Site) -> Level {
        let (improving, experienced) = match (site, self.speed) {
            (Site::Lichess, _) => (1100, 1500),
            // A rating is only ever of blitz or rapid.
            (Site::ChessCom, Speed::Bullet | Speed::Blitz) => (500, 1100),
            (Site::ChessCom, Speed::Rapid | Speed::Classical | Speed::Daily) => (800, 1350),
        };
        if self.value >= experienced {
            Level::Experienced
        } else if self.value >= improving {
            Level::Improving
        } else {
            Level::Beginner
        }
    }

    pub fn is_uncertain(&self) -> bool {
        self.deviation
            .is_none_or(|deviation| deviation > HIGHEST_CERTAIN_DEVIATION)
    }
}

/// The Level that suits the player, judged by all their Accounts.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Suggestion {
    pub level: Level,
    /// Whether every rating is uncertain.
    pub is_uncertain: bool,
}

impl Suggestion {
    /// The highest Level counts, since an old or little used Account is often
    /// rated too low. Uncertain ratings only count when there are no others.
    pub fn from_ratings(ratings: impl IntoIterator<Item = (Site, Rating)>) -> Option<Self> {
        ratings
            .into_iter()
            .map(|(site, rating)| Self {
                level: rating.level(site),
                is_uncertain: rating.is_uncertain(),
            })
            .max_by_key(|suggestion| (!suggestion.is_uncertain, suggestion.level))
    }
}
