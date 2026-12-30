//! Which games to ask a site for, and what an answer means. The games kept for an
//! Account have an unbroken period, from `kept_from` to `checked_at`. Whatever
//! stops a fetch, the period never has a hole.

use std::collections::VecDeque;

use jiff::{SignedDuration, Timestamp, ToSpan, Zoned, tz::TimeZone};

use crate::{
    Account, FetchedGame, LichessAsk, Site, Speed,
    selection::{month_end, month_start},
};

/// How long the player waits between checks of an Account.
pub(crate) const CHECK_WAIT: SignedDuration = SignedDuration::from_mins(10);
/// How long the player waits between fetches of older games of an Account.
pub(crate) const OLDER_WAIT: SignedDuration = SignedDuration::from_mins(1);

/// The games in one answer from Lichess. It may give a few more.
const PAGE: usize = 250;
/// Enough games for a first fetch, or one of older games.
const MOST_GAMES: usize = 1000;

/// Lichess goes by when a game started, so one may have been going on during the
/// last check.
const OVERLAP: SignedDuration = SignedDuration::from_hours(24);
/// How long before a check a Daily game may have started to be found.
const DAILY_REACH: SignedDuration = SignedDuration::from_hours(90 * 24);
/// How often to ask for Daily games of an Account without any.
const DAILY_WAIT: SignedDuration = SignedDuration::from_hours(7 * 24);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FetchKind {
    /// Looks for new games. The first one fetches the last 12 months.
    Check,
    /// The 12 months before those that are kept.
    Older,
}

/// What to ask the site of the Account.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Ask {
    /// When the Account on Lichess was made.
    Joined,
    Lichess(LichessAsk),
    /// The months Chess.com lists.
    Months,
    /// A month written `2024-03`, and what Chess.com called it the last time.
    Month {
        month: String,
        etag: Option<String>,
    },
}

/// What the site said to the `Ask` of the same name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Answer {
    /// `None` if Lichess does not say.
    Joined(Option<Timestamp>),
    Lichess {
        games: Vec<FetchedGame>,
        /// All games in the answer, also those left out.
        lines: usize,
        /// When the first of them started.
        oldest_start: Option<Timestamp>,
    },
    Months(Vec<String>),
    Month {
        games: Vec<FetchedGame>,
        etag: Option<String>,
    },
    /// The month is as it was.
    Unchanged,
}

/// What is known of the games of an Account before a fetch.
pub(crate) struct Known {
    pub(crate) first_month: Option<String>,
    pub(crate) kept_from: Option<Timestamp>,
    /// When the last check that succeeded began.
    pub(crate) checked_at: Option<Timestamp>,
    /// The last check, also a failed one.
    pub(crate) tried_at: Option<Timestamp>,
    pub(crate) older_at: Option<Timestamp>,
    pub(crate) daily_at: Option<Timestamp>,
    pub(crate) has_daily: bool,
    pub(crate) is_kept_up_to_date: bool,
}

/// A month of Chess.com whose games are kept.
#[derive(Debug)]
pub(crate) struct KeptMonth {
    pub(crate) month: String,
    /// Whether it is never fetched again.
    pub(crate) for_good: bool,
    pub(crate) etag: Option<String>,
}

/// What to store of an answer. Nothing about what is `None`.
#[derive(Default)]
pub(crate) struct Taken {
    pub(crate) first_month: Option<String>,
    /// Those that are kept already are dropped.
    pub(crate) games: Vec<FetchedGame>,
    pub(crate) month: Option<TakenMonth>,
    pub(crate) kept_from: Option<Timestamp>,
    pub(crate) checked_at: Option<Timestamp>,
    pub(crate) daily_at: Option<Timestamp>,
}

pub(crate) struct TakenMonth {
    pub(crate) month: String,
    /// All games of the month and its `ETag`. `None` if it did not change.
    pub(crate) new: Option<(Vec<FetchedGame>, Option<String>)>,
}

/// Whole minutes until something may be done again, 0 if it may now. A time in
/// the future is from a clock that was wrong, and counts as never.
pub(crate) fn opens_in(last: Option<Timestamp>, wait: SignedDuration, now: Timestamp) -> i64 {
    let passed = last.map(|last| now.duration_since(last));
    match passed.filter(|passed| !passed.is_negative()) {
        Some(passed) if passed < wait => {
            let minutes = (wait - passed).as_millis().unsigned_abs().div_ceil(60_000);
            i64::try_from(minutes).unwrap_or(i64::MAX)
        }
        _ => 0,
    }
}

/// Whether a month of Chess.com is over. Games may still be added for a while.
pub(crate) fn is_over(month: &str, now: Timestamp) -> bool {
    month_end(month, &TimeZone::UTC).is_some_and(|end| now >= end + SignedDuration::from_hours(48))
}

/// Months go by the clock of the site on Chess.com, and by that of the player on
/// Lichess.
pub(crate) fn zone_of(site: Site, zone: &TimeZone) -> TimeZone {
    match site {
        Site::Lichess => zone.clone(),
        Site::ChessCom => TimeZone::UTC,
    }
}

/// The month it is in, written `2024-03`.
pub(crate) fn month_of(at: Timestamp, zone: &TimeZone) -> String {
    at.to_zoned(zone.clone()).strftime("%Y-%m").to_string()
}

impl Known {
    /// Where the unbroken period starts. A time in the future is from a clock
    /// that was wrong: then nothing is known.
    pub(crate) fn kept_from(&self, now: Timestamp) -> Option<Timestamp> {
        self.kept_from.filter(|&from| from <= now)
    }

    /// Whether the Account may have games from before those that are kept.
    pub(crate) fn has_older(&self, site: Site, now: &Zoned) -> bool {
        let Some(kept_from) = self.kept_from(now.timestamp()) else {
            return false;
        };
        let first = self.first_month.as_deref();
        let first = first.and_then(|month| month_start(month, &zone_of(site, now.time_zone())));
        first.is_none_or(|first| first < kept_from)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    First,
    /// A check after the first. It reaches the present, or stores nothing that
    /// says so.
    Later,
    Older,
}

/// One fetch for one Account, in progress. `Trainer::take_answer` brings it on.
#[derive(Debug)]
pub struct Fetching {
    pub(crate) account: Account,
    pub(crate) kind: FetchKind,
    stage: Stage,
    /// Not when it ends: a game that starts meanwhile is for the next check.
    pub(crate) began: Timestamp,
    zone: TimeZone,
    /// Where the period it asks for starts.
    since: Timestamp,
    /// Where the games kept before it start. When it began if there are none.
    kept_from: Timestamp,
    asks: VecDeque<Ask>,
    /// The games received so far.
    games: usize,
    /// The same with those left out.
    lines: usize,
    /// The games of a later check on Lichess, until all are there. The newest
    /// come first, so without the rest they would leave a hole.
    held: Vec<FetchedGame>,
    /// Those kept when it began.
    months: Vec<KeptMonth>,
}

impl Fetching {
    /// `None` if there is nothing that older games can go on from.
    pub(crate) fn new(
        account: &Account,
        kind: FetchKind,
        known: &Known,
        months: Vec<KeptMonth>,
        now: &Zoned,
    ) -> Option<Self> {
        let began = now.timestamp();
        let zone = zone_of(account.site(), now.time_zone());
        let (stage, kept_from) = match (kind, known.kept_from(began)) {
            (FetchKind::Check, None) => (Stage::First, began),
            (FetchKind::Check, Some(from)) => (Stage::Later, from),
            (FetchKind::Older, from) => (Stage::Older, from?),
        };
        let since = if stage == Stage::Later {
            let checked_at = known.checked_at.filter(|&at| at <= began);
            checked_at.unwrap_or(kept_from) - OVERLAP
        } else {
            let kept_from = kept_from.to_zoned(zone.clone());
            kept_from.saturating_sub(12.months()).timestamp()
        };
        let mut fetching = Self {
            account: account.clone(),
            kind,
            stage,
            began,
            zone,
            since,
            kept_from,
            asks: VecDeque::new(),
            games: 0,
            lines: 0,
            held: vec![],
            months,
        };
        match account.site() {
            Site::Lichess => fetching.start_on_lichess(known),
            Site::ChessCom => fetching.start_on_chess_com(),
        }
        Some(fetching)
    }

    fn start_on_lichess(&mut self, known: &Known) {
        if self.stage != Stage::Later && known.first_month.is_none() {
            self.asks.push_back(Ask::Joined);
        }
        let is_older = self.stage == Stage::Older;
        self.asks.push_back(Ask::Lichess(LichessAsk {
            speeds: Speed::ALL.to_vec(),
            since: Some(self.since),
            until: is_older.then(|| just_before(self.kept_from)),
            most_games: PAGE,
        }));
        let daily_is_due = known.has_daily || opens_in(known.daily_at, DAILY_WAIT, self.began) == 0;
        if self.stage == Stage::Later && daily_is_due {
            self.asks.push_back(Ask::Lichess(LichessAsk {
                speeds: vec![Speed::Daily],
                since: Some(self.began - DAILY_REACH),
                until: None,
                most_games: PAGE,
            }));
        }
    }

    fn start_on_chess_com(&mut self) {
        // A month is never split.
        let first = month_of(self.since, &self.zone);
        self.since = month_start(&first, &self.zone).unwrap_or(self.since);
        let this_month = month_of(self.began, &self.zone);
        let kept: Vec<_> = self.months.iter().map(|it| it.month.clone()).collect();
        if self.stage == Stage::Later && kept.contains(&this_month) {
            self.ask_for(kept);
        } else {
            self.asks.push_back(Ask::Months);
        }
    }

    /// Asks for those of the months that are in the period and may have changed.
    fn ask_for(&mut self, mut months: Vec<String>) {
        let since = month_of(self.since, &self.zone);
        let kept_from = month_of(self.kept_from, &self.zone);
        let kept = |month: &String| self.months.iter().find(|kept| kept.month == *month);
        months.retain(|month| {
            let is_in_period = match self.stage {
                Stage::First => since <= *month,
                Stage::Later => kept_from <= *month,
                Stage::Older => since <= *month && *month < kept_from,
            };
            is_in_period && !kept(month).is_some_and(|kept| kept.for_good)
        });
        months.sort();
        // The unbroken period grows from where it is.
        if self.stage != Stage::Later {
            months.reverse();
        }
        let asks = months.into_iter().map(|month| Ask::Month {
            etag: kept(&month).and_then(|kept| kept.etag.clone()),
            month,
        });
        self.asks = asks.collect();
    }

    /// What to ask next. `None` when the fetch is done.
    pub fn next(&self) -> Option<&Ask> {
        self.asks.front()
    }

    /// Games received so far.
    pub fn games(&self) -> usize {
        self.games
    }

    /// About how many games it stops after. `None` for a check, which takes all
    /// that are new.
    pub fn most_games(&self) -> Option<usize> {
        (self.stage != Stage::Later).then_some(MOST_GAMES)
    }

    pub(crate) fn stop(&mut self) {
        self.asks.clear();
    }

    /// What to store of the answer to `next`, which moves on.
    pub(crate) fn take(&mut self, answer: Answer) -> Taken {
        match (self.asks.pop_front(), answer) {
            (Some(Ask::Joined), Answer::Joined(at)) => Taken {
                first_month: at.map(|at| month_of(at, &self.zone)),
                ..Taken::default()
            },
            (
                Some(Ask::Lichess(ask)),
                Answer::Lichess {
                    games,
                    lines,
                    oldest_start,
                },
            ) => self.take_page(ask, games, lines, oldest_start),
            (Some(Ask::Months), Answer::Months(listed)) => {
                // Without any games, there are none before this month.
                let this_month = || month_of(self.began, &self.zone);
                let first_month = listed.iter().min().cloned().or_else(|| Some(this_month()));
                self.ask_for(listed);
                let taken = if self.asks.is_empty() {
                    self.complete()
                } else {
                    Taken::default()
                };
                Taken {
                    first_month,
                    ..taken
                }
            }
            (Some(Ask::Month { month, .. }), Answer::Month { games, etag }) => {
                self.take_month(month, Some((games, etag)))
            }
            (Some(Ask::Month { month, .. }), Answer::Unchanged) => self.take_month(month, None),
            // Not an answer to what was asked.
            _ => {
                self.stop();
                Taken::default()
            }
        }
    }

    fn take_page(
        &mut self,
        ask: LichessAsk,
        games: Vec<FetchedGame>,
        lines: usize,
        oldest_start: Option<Timestamp>,
    ) -> Taken {
        self.games += games.len();
        self.lines += lines;
        let is_daily = ask.speeds == [Speed::Daily];
        let is_full = lines >= PAGE;
        // Where this page ends, and the next goes on.
        let end = match oldest_start {
            Some(oldest) if is_full && ask.until.is_none_or(|until| oldest <= until) => oldest,
            // Without knowing it, nothing can be said about what is complete.
            _ if is_full => {
                self.stop();
                return Taken::default();
            }
            _ => self.since,
        };
        let takes_all = is_daily || self.stage == Stage::Later;
        if is_full && (takes_all || self.lines < MOST_GAMES) {
            self.asks.push_front(Ask::Lichess(LichessAsk {
                until: Some(just_before(end)),
                ..ask
            }));
        }
        if is_daily {
            return Taken {
                games,
                daily_at: (!is_full).then_some(self.began),
                ..Taken::default()
            };
        }
        if self.stage == Stage::Later {
            self.held.extend(games);
            if is_full {
                return Taken::default();
            }
            return Taken {
                games: std::mem::take(&mut self.held),
                ..self.complete()
            };
        }
        Taken {
            games,
            ..self.back_to(end)
        }
    }

    /// `new` has all games of the month and its `ETag`, if it changed.
    fn take_month(
        &mut self,
        month: String,
        new: Option<(Vec<FetchedGame>, Option<String>)>,
    ) -> Taken {
        self.games += new.as_ref().map_or(0, |(games, _)| games.len());
        let mut taken = Taken::default();
        if self.asks.is_empty() {
            taken = self.complete();
        } else if self.stage != Stage::Later {
            if self.games >= MOST_GAMES {
                self.stop();
            }
            if let Some(start) = month_start(&month, &self.zone) {
                taken = self.back_to(start);
            }
        }
        Taken {
            month: Some(TakenMonth { month, new }),
            ..taken
        }
    }

    /// Everything that was asked for is there.
    fn complete(&self) -> Taken {
        match self.stage {
            Stage::First | Stage::Older => self.back_to(self.since),
            Stage::Later => Taken {
                checked_at: Some(self.began),
                ..Taken::default()
            },
        }
    }

    /// Everything from `kept_from` on is there.
    fn back_to(&self, kept_from: Timestamp) -> Taken {
        let is_first = self.stage == Stage::First;
        Taken {
            kept_from: Some(kept_from),
            checked_at: is_first.then_some(self.began),
            daily_at: is_first.then_some(self.began),
            ..Taken::default()
        }
    }
}

/// Lichess includes the times it is asked for, in milliseconds.
fn just_before(at: Timestamp) -> Timestamp {
    at - SignedDuration::from_millis(1)
}
