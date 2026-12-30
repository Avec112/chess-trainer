//! Which games the player has chosen for Turning Points.

use jiff::{Timestamp, ToSpan, civil::Date, tz::TimeZone};
use serde::{Deserialize, Serialize};

use crate::{Account, GameResult, Side, Speed, turning_point};

/// How many games of each Account a run takes.
pub const GAMES_IN_RUN: usize = 20;
/// The most months a run fetches from Chess.com for an Account.
pub const MOST_MONTHS: usize = 24;

/// A finished game as a site gave it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FetchedGame {
    /// Where it is on the site, which tells it from every other game.
    pub address: String,
    pub ended_at: Timestamp,
    pub speed: Speed,
    /// The player's.
    pub side: Side,
    pub result: GameResult,
    pub ending: Ending,
    /// The player's, after the game. `None` if the site does not say.
    pub rating: Option<u32>,
    pub opponent_rating: Option<u32>,
    /// What the site calls the opening.
    pub opening: Option<String>,
    pub moves: String,
}

/// How a game ended, whoever won.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Ending {
    Checkmate,
    Resignation,
    Time,
    /// One of the players left the game.
    Left,
    /// Also every draw.
    Other,
}

impl Ending {
    pub(crate) const ALL: [Self; 5] = [
        Self::Checkmate,
        Self::Resignation,
        Self::Time,
        Self::Left,
        Self::Other,
    ];

    /// The name it is stored under.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Checkmate => "checkmate",
            Self::Resignation => "resignation",
            Self::Time => "time",
            Self::Left => "left",
            Self::Other => "other",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|ending| ending.name() == name)
    }
}

/// What a run asks Lichess for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LichessAsk {
    pub speeds: Vec<Speed>,
    pub since: Option<Timestamp>,
    pub until: Option<Timestamp>,
    pub most_games: usize,
}

/// How many games to ask Lichess for next, after it was asked for `asked` and
/// gave `answered`, of which `new_games` are to be gone through. `None` when
/// there is no need, or there are no more.
pub fn lichess_more(asked: usize, answered: usize, new_games: usize) -> Option<usize> {
    (answered >= asked && new_games < GAMES_IN_RUN).then(|| asked + GAMES_IN_RUN - new_games)
}

/// When a month written `2024-03` starts in `zone`.
pub(crate) fn month_start(month: &str, zone: &TimeZone) -> Option<Timestamp> {
    let first: Date = format!("{month}-01").parse().ok()?;
    Some(first.to_zoned(zone.clone()).ok()?.timestamp())
}

/// When the month after it starts.
pub(crate) fn month_end(month: &str, zone: &TimeZone) -> Option<Timestamp> {
    let first: Date = format!("{month}-01").parse().ok()?;
    let next = first.checked_add(1.month()).ok()?;
    Some(next.to_zoned(zone.clone()).ok()?.timestamp())
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Selection {
    /// The ticked Accounts.
    pub accounts: Vec<Account>,
    pub speeds: Vec<Speed>,
    /// A month is written `2024-03`. `None` is no limit.
    pub from_month: Option<String>,
    pub to_month: Option<String>,
}

impl Selection {
    /// Whether a game is one of those chosen. Its month is that where the
    /// player is.
    pub(crate) fn holds(
        &self,
        account: &Account,
        speed: Speed,
        ended_at: Timestamp,
        zone: &TimeZone,
    ) -> bool {
        // The sites see no difference between upper and lower case.
        let is_ticked = self.accounts.iter().any(|ticked| {
            ticked.site() == account.site()
                && ticked.username().eq_ignore_ascii_case(account.username())
        });
        let day = turning_point::day(ended_at, zone);
        is_ticked && self.speeds.contains(&speed) && self.has_month(&day[..7])
    }

    /// Whether a month is in the period.
    pub(crate) fn has_month(&self, month: &str) -> bool {
        self.from_month.as_deref().is_none_or(|from| from <= month)
            && self.to_month.as_deref().is_none_or(|to| month <= to)
    }

    /// Whether the months are months, and do not end before they start.
    pub(crate) fn has_valid_period(&self) -> bool {
        let is_month =
            |month: &String| month.len() == 7 && format!("{month}-01").parse::<Date>().is_ok();
        let mut months = self.from_month.iter().chain(&self.to_month);
        let is_backwards = matches!(
            (&self.from_month, &self.to_month),
            (Some(from), Some(to)) if from > to
        );
        months.all(is_month) && !is_backwards
    }
}
