//! Whether the player has become better since they began to train.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap, HashSet},
    slice,
};

use jiff::{Timestamp, ToSpan, Zoned, civil::Date};
use serde::{Deserialize, Serialize};

use crate::{
    Account, Change, Ending, FetchedGame, Focus, GameCounts, GameReport, GameResult, KeptAccount,
    Motif, Opening, OpeningInGames, Results, Side, Speed,
    comparison::{share_z, strength_z},
    games::{Sorted, Training},
    storage::{ExerciseTry, LineTry, SnapshotTry},
};

/// The fewest games on each side of `began_on` that are compared, and the most.
const FEWEST: usize = 30;
const NEWEST: usize = 100;

/// The fewest games since `began_on` to show charts of them alone.
const FEWEST_SINCE: usize = 20;

const MOST_OPENINGS: usize = 5;

/// The fewest games in an Opening on each side of the day it was learned.
const FEWEST_IN_OPENING: usize = 10;

/// How many of the first Exercises with a Motif are compared with as many of the
/// latest.
pub(crate) const EXERCISES: usize = 20;

/// The days, today included, that decide what was trained most and how the
/// training was split.
const LATELY: i32 = 30;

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
    /// What is chosen to focus on first, in that order, and then what was
    /// trained most in the last 30 days.
    pub trained: Vec<Trained>,
    /// Those with training, the oldest first.
    pub trained_days: Vec<TrainedDay>,
    /// `None` if no games are kept.
    pub played: Option<Played>,
    /// `None` if nothing was timed in the last 30 days.
    pub split: Option<Split>,
    pub focus: Focus,
    /// From Monday to Sunday. Empty without a plan.
    pub planned_days: Vec<PlannedDay>,
}

/// A day of the week the player plans to train. Both ways through JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedDay {
    /// 1 is Monday, and 7 is Sunday, in every region.
    pub weekday: u8,
    /// `18:30`, where the player is. `None` if they chose no time.
    pub time: Option<String>,
}

/// What was completed on a day, each time it was.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct TrainedDay {
    pub day: String,
    pub lines: u32,
    pub snapshots: u32,
    pub exercises: u32,
}

/// The days with games of any Account at any Speed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Played {
    /// The oldest first.
    pub days: Vec<PlayedDay>,
    /// The days `from` and `to`, and days before `from` or after `to`, may have
    /// games that are not fetched. Of the Accounts with games kept, `from` is
    /// the latest `kept_from`, and `to` the earliest of the last checks of
    /// those kept up to date, or the latest check of all if none is.
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayedDay {
    pub day: String,
    pub games: u32,
}

/// How the time of the last 30 days was split, in milliseconds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Split {
    /// Lines and Snapshots.
    pub openings: u64,
    /// Those of every Motif but Turning points from your games.
    pub exercises: u64,
    pub your_games: u64,
}

/// How something the player trains goes now, and how it went before. The games
/// are of all Accounts and Speeds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Trained {
    pub what: TrainedIn,
    pub standing: TrainedStanding,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrainedIn {
    Opening {
        id: String,
        name: String,
        side: Side,
    },
    /// In what is trained, never Turning points from your games, since its Exercises are not
    /// of even difficulty.
    Motif { motif: Motif },
}

impl TrainedIn {
    pub(crate) fn opening(opening: &Opening) -> Self {
        Self::Opening {
            id: opening.id.clone(),
            name: opening.name.clone(),
            side: opening.side,
        }
    }

    pub(crate) fn opening_id(&self) -> Option<&str> {
        match self {
            Self::Opening { id, .. } => Some(id),
            Self::Motif { .. } => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum TrainedStanding {
    /// Games since the Opening was learned, or different Exercises.
    Waiting { have: usize, need: usize },
    /// An Opening with too few games from before.
    OnlyNow { now: Share },
    Compared {
        before: Share,
        now: Share,
        /// Never one of the "Looks" words.
        change: Change,
    },
}

/// For an Opening, the games where the player did not leave the Lines first. For
/// a Motif, the Exercises that were right on the first try.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Share {
    pub right: u32,
    pub of: u32,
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
    /// `None` if no games are kept.
    pub answer: Option<Progressed>,
    /// `None` if no game has a rating.
    pub rating: Option<RatingChange>,
    /// After each game with a rating, the oldest first.
    pub ratings: Vec<RatingPoint>,
    /// Since `began_on`. `None` with fewer than 20 games.
    pub since: Option<GameCharts>,
    pub all: GameCharts,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameCharts {
    /// Those that can be read, as in Your Games.
    pub games: usize,
    /// The five most played, the most frequent first.
    pub openings: Vec<OpeningInGames>,
    /// All the rest, also games without a name for the opening. `None` if there
    /// are none.
    pub other: Option<Results>,
    /// The most frequent first, without those that never happened.
    pub losses: Vec<Loss>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Loss {
    pub ending: Ending,
    pub games: usize,
}

/// Whether the results are better since the player began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Progressed {
    /// Too few games from before the player began. Waiting does not help.
    NothingBefore {
        games: usize,
        of: usize,
    },
    TooEarly {
        games: usize,
        of: usize,
    },
    Compared {
        change: Change,
        before: usize,
        since: usize,
    },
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
    /// When the game ended, where the player is: `2026-12-31T12:30`.
    pub at: String,
    pub rating: u32,
    pub result: GameResult,
}

/// An Account and its games in the unbroken period, the newest first.
pub(crate) type AccountGames = (KeptAccount, Vec<FetchedGame>);

impl ShownGames {
    /// `sorted` has the games of all the Accounts in `kept`, in the same order.
    /// `chosen` is what the player chose to see, if they have. Also every opening
    /// in the games that the charts start with. `None` without an Account.
    pub(crate) fn new(
        openings: &[Opening],
        kept: &[AccountGames],
        sorted: &[Option<Sorted>],
        chosen: Option<(Account, Option<Speed>)>,
        began_on: Date,
        now: &Zoned,
    ) -> Option<(Self, Vec<OpeningInGames>)> {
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

        let of_accounts = kept
            .iter()
            .flat_map(|(kept, games)| games.iter().map(move |game| (&kept.account, game)));
        let read: Vec<_> = of_accounts
            .zip(sorted)
            .filter(|((of, game), _)| **of == account.account && Some(game.speed) == speed)
            .filter_map(|((_, game), sorted)| Some((game, sorted.as_ref()?)))
            .collect();
        let read_since: Vec<_> = read
            .iter()
            .copied()
            .filter(|(_, sorted)| sorted.game.played_on >= Some(began_on))
            .collect();

        let ended = |game: &FetchedGame| game.ended_at.to_zoned(now.time_zone().clone());
        let day = |game: &FetchedGame| ended(game).date();
        let games = games.iter().filter(|game| Some(game.speed) == speed);
        let since = games.clone().filter(|game| day(game) >= began_on).count();
        let answer = speed.map(|_| progressed(games.clone(), |game| day(game) >= began_on));
        let rated: Vec<_> = games
            .filter_map(|game| Some((ended(game), game.rating?, game.result)))
            .collect();
        let before = rated.iter().find(|(ended, ..)| ended.date() < began_on);
        let rating = before.or(rated.last()).map(|(_, before, _)| RatingChange {
            before: *before,
            now: rated[0].1,
            games: since,
        });
        let point = |(ended, rating, result): (Zoned, u32, GameResult)| RatingPoint {
            at: ended.strftime("%Y-%m-%dT%H:%M").to_string(),
            rating,
            result,
        };
        let (all, openings_in_all) = GameCharts::new(openings, &read);
        let (since, openings_since) = (read_since.len() >= FEWEST_SINCE)
            .then(|| GameCharts::new(openings, &read_since))
            .unzip();
        let shown = Self {
            account: account.account.clone(),
            speed,
            speeds: Speed::ALL
                .into_iter()
                .filter(|&speed| count(shown, speed, Timestamp::MIN) > 0)
                .collect(),
            answer,
            rating,
            ratings: rated.into_iter().rev().map(point).collect(),
            since,
            all,
        };
        Some((shown, openings_since.unwrap_or(openings_in_all)))
    }
}

impl GameCharts {
    /// Also every opening in the games, not only the most played.
    fn new(openings: &[Opening], games: &[(&FetchedGame, &Sorted)]) -> (Self, Vec<OpeningInGames>) {
        let counts = GameCounts::of(games.iter().map(|&(_, sorted)| sorted));
        // Only the advice depends on the training, and it is not shown here.
        let training = |_: &Opening| Training {
            is_started: false,
            first_line: String::new(),
        };
        let all_openings = GameReport::new(openings, &counts, training).openings;
        let openings: Vec<_> = all_openings.iter().take(MOST_OPENINGS).cloned().collect();
        let mut other = Results::default();
        for (game, _) in games {
            other.add(game.result.into());
        }
        for opening in &openings {
            other.subtract(opening.results);
        }
        let lost_by = |ending| {
            let is_it =
                |game: &FetchedGame| game.result == GameResult::Lost && game.ending == ending;
            games.iter().filter(|(game, _)| is_it(game)).count()
        };
        let mut losses: Vec<_> = Ending::ALL
            .map(|ending| Loss {
                ending,
                games: lost_by(ending),
            })
            .into_iter()
            .filter(|loss| loss.games > 0)
            .collect();
        losses.sort_by_key(|loss| Reverse(loss.games));
        let charts = Self {
            games: games.len(),
            openings,
            other: (other.games() > 0).then_some(other),
            losses,
        };
        (charts, all_openings)
    }
}

/// Compares the results, never the player's rating, which goes up and down by
/// itself. `games` are the newest first.
fn progressed<'a>(
    games: impl Iterator<Item = &'a FetchedGame>,
    is_since: impl Fn(&FetchedGame) -> bool,
) -> Progressed {
    let (mut before, mut since) = (vec![], vec![]);
    for game in games {
        let Some(opponent) = game.opponent_rating else {
            continue;
        };
        let score = match game.result {
            GameResult::Won => 1.0,
            GameResult::Drawn => 0.5,
            GameResult::Lost => 0.0,
        };
        let group = if is_since(game) {
            &mut since
        } else {
            &mut before
        };
        if group.len() < NEWEST {
            group.push((opponent, score));
        }
    }
    let of = FEWEST;
    if before.len() < FEWEST {
        let games = before.len();
        Progressed::NothingBefore { games, of }
    } else if since.len() < FEWEST {
        let games = since.len();
        Progressed::TooEarly { games, of }
    } else {
        Progressed::Compared {
            change: Change::from_z(strength_z(&before, &since)),
            before: before.len(),
            since: since.len(),
        }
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

/// Everything the player has trained, in order.
pub(crate) struct Log {
    pub(crate) lines: Vec<LineTry>,
    pub(crate) snapshots: Vec<SnapshotTry>,
    pub(crate) exercises: Vec<ExerciseTry>,
}

/// A game in an Opening.
struct GameIn<'a> {
    opening_id: &'a str,
    played_on: Date,
    left_by_player: bool,
}

/// Whether each different Exercise with a Motif was right the first time, in
/// order. `at_level` has the ids of those at the player's Level.
pub(crate) fn first_tries(log: &Log, motif: Motif, at_level: &HashSet<&str>) -> Vec<bool> {
    let tries = log.exercises.iter().filter(|it| it.motif == motif);
    let mut met = HashSet::new();
    tries
        .filter(|it| at_level.contains(it.exercise_id.as_str()) && met.insert(&it.exercise_id))
        .map(|it| it.is_right)
        .collect()
}

/// `openings` are in the order of the Register, and `motifs` in that of
/// `Motif::ALL`, each with its `first_tries`. The time of a Motif includes tries
/// at other Levels, while its share does not.
pub(crate) fn trained(
    all_openings: &[Opening],
    openings: Vec<&Opening>,
    motifs: &[(Motif, Vec<bool>)],
    learned_on: &HashMap<String, Date>,
    sorted: &[Option<Sorted>],
    log: &Log,
    today: Date,
) -> Vec<Trained> {
    let games: Vec<_> = sorted
        .iter()
        .flatten()
        .filter_map(|sorted| {
            Some(GameIn {
                opening_id: &sorted.opening(all_openings)?.id,
                played_on: sorted.game.played_on?,
                left_by_player: sorted.left_by_player(),
            })
        })
        .collect();

    let mut trained = vec![];
    for opening in openings {
        let days = opening.lines.iter().filter_map(|l| learned_on.get(&l.id));
        let Some(&learned_on) = days.min() else {
            continue;
        };
        let lines = log.lines.iter();
        let lines = lines.filter(|it| opening.lines.iter().any(|line| line.id == it.line_id));
        let snapshots = log.snapshots.iter();
        let snapshots = snapshots.filter(|it| it.opening_id == opening.id);
        let millis = time_lately(
            lines
                .map(|it| (it.completed_on, it.millis))
                .chain(snapshots.map(|it| (it.tried_on, it.millis))),
            today,
        );
        let what = TrainedIn::opening(opening);
        let games = games.iter().filter(|game| game.opening_id == opening.id);
        let standing = TrainedStanding::of_opening(games, learned_on);
        trained.push((millis, Trained { what, standing }));
    }
    for &(motif, ref first_tries) in motifs {
        if first_tries.is_empty() {
            continue;
        }
        let tries = log.exercises.iter().filter(|it| it.motif == motif);
        let millis = time_lately(tries.map(|it| (it.tried_on, it.millis)), today);
        let what = TrainedIn::Motif { motif };
        let standing = TrainedStanding::of_motif(first_tries);
        trained.push((millis, Trained { what, standing }));
    }
    trained.sort_by_key(|&(millis, _)| Reverse(millis));
    trained.into_iter().map(|(_, trained)| trained).collect()
}

/// The milliseconds of the tries in the last 30 days.
fn time_lately(tries: impl Iterator<Item = (Date, u32)>, today: Date) -> u64 {
    let first_day = today.saturating_sub((LATELY - 1).days());
    let lately = tries.filter(|&(day, _)| first_day <= day);
    lately.map(|(_, millis)| u64::from(millis)).sum()
}

pub(crate) fn trained_days(log: &Log, learned_on: &HashMap<String, Date>) -> Vec<TrainedDay> {
    let learned_in_log: HashSet<_> = log
        .lines
        .iter()
        .filter(|it| it.is_learn)
        .map(|it| (it.line_id.as_str(), it.completed_on))
        .collect();
    // Lines were learned before there was a log.
    let before_log = learned_on
        .iter()
        .map(|(line_id, &day)| (line_id.as_str(), day))
        .filter(|learned| !learned_in_log.contains(learned))
        .map(|(_, day)| day);

    // The Lines, Snapshots and Exercises of each day.
    let mut days = BTreeMap::<Date, [u32; 3]>::new();
    for day in log.lines.iter().map(|it| it.completed_on).chain(before_log) {
        days.entry(day).or_default()[0] += 1;
    }
    for it in &log.snapshots {
        days.entry(it.tried_on).or_default()[1] += 1;
    }
    for it in &log.exercises {
        days.entry(it.tried_on).or_default()[2] += 1;
    }
    days.into_iter()
        .map(|(day, [lines, snapshots, exercises])| TrainedDay {
            day: day.to_string(),
            lines,
            snapshots,
            exercises,
        })
        .collect()
}

impl Played {
    pub(crate) fn new(kept: &[AccountGames], now: &Zoned) -> Option<Self> {
        let with_games = kept.iter().filter(|(_, games)| !games.is_empty());
        let accounts = with_games.clone().map(|(account, _)| account);
        let from = accounts
            .clone()
            .filter_map(|it| it.kept_from.clone())
            .max()?;
        // Without a day, the clock has been set back since the check.
        let days_ago = |it: &KeptAccount| it.checked_days_ago.unwrap_or(0);
        let up_to_date = accounts.clone().filter(|it| it.is_kept_up_to_date);
        let days_ago = match up_to_date.map(days_ago).max() {
            Some(longest) => longest,
            None => accounts.map(days_ago).min()?,
        };

        let mut days = BTreeMap::<Date, u32>::new();
        for game in with_games.flat_map(|(_, games)| games) {
            let day = game.ended_at.to_zoned(now.time_zone().clone()).date();
            *days.entry(day).or_default() += 1;
        }
        let played_day = |(day, games): (Date, u32)| PlayedDay {
            day: day.to_string(),
            games,
        };
        Some(Self {
            days: days.into_iter().map(played_day).collect(),
            from,
            to: now.date().saturating_sub(days_ago.days()).to_string(),
        })
    }
}

impl Split {
    pub(crate) fn new(log: &Log, today: Date) -> Option<Self> {
        let lines = log.lines.iter().map(|it| (it.completed_on, it.millis));
        let snapshots = log.snapshots.iter().map(|it| (it.tried_on, it.millis));
        let exercises = |is_from_games| {
            let tries = log.exercises.iter();
            let tries = tries.filter(|it| (it.motif == Motif::YourGames) == is_from_games);
            time_lately(tries.map(|it| (it.tried_on, it.millis)), today)
        };
        let split = Self {
            openings: time_lately(lines.chain(snapshots), today),
            exercises: exercises(false),
            your_games: exercises(true),
        };
        (split.openings + split.exercises + split.your_games > 0).then_some(split)
    }
}

impl TrainedStanding {
    /// The games on the day itself may be from before or after, and do not count.
    fn of_opening<'a>(games: impl Iterator<Item = &'a GameIn<'a>>, learned_on: Date) -> Self {
        let (mut before, mut now) = (vec![], vec![]);
        for game in games {
            if game.played_on < learned_on {
                before.push(!game.left_by_player);
            } else if game.played_on > learned_on {
                now.push(!game.left_by_player);
            }
        }
        if now.len() < FEWEST_IN_OPENING {
            Self::Waiting {
                have: now.len(),
                need: FEWEST_IN_OPENING,
            }
        } else if before.len() < FEWEST_IN_OPENING {
            let now = Share::new(&now);
            Self::OnlyNow { now }
        } else {
            Self::compared(&before, &now)
        }
    }

    /// Whether each different Exercise was right the first time, in order.
    fn of_motif(first_tries: &[bool]) -> Self {
        let (have, need) = (first_tries.len(), 2 * EXERCISES);
        if have < need {
            return Self::Waiting { have, need };
        }
        Self::compared(&first_tries[..EXERCISES], &first_tries[have - EXERCISES..])
    }

    fn compared(before: &[bool], now: &[bool]) -> Self {
        let (before, now) = (Share::new(before), Share::new(now));
        let change = match Change::from_z(share_z(before, now)) {
            Change::LooksBetter | Change::LooksLower => Change::NoClearChange,
            change => change,
        };
        Self::Compared {
            before,
            now,
            change,
        }
    }
}

impl Share {
    pub(crate) fn new(tries: &[bool]) -> Self {
        Self {
            right: tries.iter().filter(|&&is_right| is_right).count() as u32,
            of: tries.len() as u32,
        }
    }
}
