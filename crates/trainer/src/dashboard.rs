//! Whether the player has become better since they began to train.

use std::slice;

use jiff::{Timestamp, ToSpan, Zoned, civil::Date};
use serde::Serialize;

use crate::{Account, FetchedGame, KeptAccount, Speed};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    /// The day the player began to train, `2026-01-30`.
    pub began_on: String,
    pub today: String,
    /// Every Account, as in Your Games.
    pub accounts: Vec<KeptAccount>,
    /// `None` without an Account.
    pub shown: Option<ShownGames>,
}

/// The games of one Account at one Speed, since ratings cannot be added
/// together.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShownGames {
    pub account: Account,
    /// `None` if no games are kept.
    pub speed: Option<Speed>,
    /// Those with kept games, in the order of `Speed::ALL`.
    pub speeds: Vec<Speed>,
    /// `None` if no game has a rating.
    pub rating: Option<RatingChange>,
    /// The last of each day, the oldest first.
    pub ratings: Vec<RatingPoint>,
    /// Where the chart starts until the player asks for all: 6 months before
    /// `began_on`.
    pub ratings_from: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingChange {
    /// The last before `began_on`, or the first since if there is none.
    pub before: u32,
    pub now: u32,
    /// Since `began_on`, also those without a rating.
    pub games: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RatingPoint {
    pub day: String,
    pub rating: u32,
}

/// An Account and its games in the unbroken period, the newest first.
pub(crate) type AccountGames = (KeptAccount, Vec<FetchedGame>);

impl ShownGames {
    /// `chosen` is what the player chose to see, if they have. `None` without an
    /// Account.
    pub(crate) fn new(
        kept: &[AccountGames],
        chosen: Option<(Account, Option<Speed>)>,
        began_on: Date,
        now: &Zoned,
    ) -> Option<Self> {
        let year_ago = now.saturating_sub(12.months()).timestamp();
        let chosen = chosen.and_then(|(account, speed)| {
            let chosen = kept.iter().find(|(it, _)| it.account == account)?;
            Some((chosen, speed))
        });
        let (shown, speed) = match chosen {
            Some((shown, speed)) => {
                let speed = speed.filter(|&speed| count(shown, speed, Timestamp::MIN) > 0);
                let most = || Some(most_played(slice::from_ref(shown), year_ago)?.1);
                (shown, speed.or_else(most))
            }
            None => match most_played(kept, year_ago) {
                Some((shown, speed)) => (shown, Some(speed)),
                None => (kept.first()?, None),
            },
        };
        let (account, games) = shown;

        let day = |game: &FetchedGame| game.ended_at.to_zoned(now.time_zone().clone()).date();
        let games = games.iter().filter(|game| Some(game.speed) == speed);
        let since = games.clone().filter(|game| day(game) >= began_on).count();
        let mut rated: Vec<_> = games
            .filter_map(|game| Some((day(game), game.rating?)))
            .collect();
        let before = rated.iter().find(|(day, _)| *day < began_on);
        let rating = before.or(rated.last()).map(|&(_, before)| RatingChange {
            before,
            now: rated[0].1,
            games: since,
        });
        rated.dedup_by_key(|(day, _)| *day);
        let point = |(day, rating): (Date, u32)| RatingPoint {
            day: day.to_string(),
            rating,
        };
        Some(Self {
            account: account.account.clone(),
            speed,
            speeds: Speed::ALL
                .into_iter()
                .filter(|&speed| count(shown, speed, Timestamp::MIN) > 0)
                .collect(),
            rating,
            ratings: rated.into_iter().rev().map(point).collect(),
            ratings_from: began_on.saturating_sub(6.months()).to_string(),
        })
    }
}

fn count((_, games): &AccountGames, speed: Speed, from: Timestamp) -> usize {
    let games = games.iter();
    games
        .filter(|game| game.speed == speed && from <= game.ended_at)
        .count()
}

/// The Account and Speed with the most games since `year_ago`, or of all time if
/// there are none. The first of those with as many.
fn most_played(kept: &[AccountGames], year_ago: Timestamp) -> Option<(&AccountGames, Speed)> {
    let most = |from| {
        kept.iter()
            .flat_map(|account| Speed::ALL.map(|speed| (account, speed)))
            .rev()
            .map(|(account, speed)| (count(account, speed, from), account, speed))
            .filter(|&(games, ..)| games > 0)
            .max_by_key(|&(games, ..)| games)
            .map(|(_, account, speed)| (account, speed))
    };
    most(year_ago).or_else(|| most(Timestamp::MIN))
}
