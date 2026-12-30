//! What the dashboard shows of the player's games.

mod common;

use std::path::PathBuf;

use common::{Calendar, back_to_0_6_0, check, environment, fetched_game};
use jiff::{SignedDuration, Timestamp, tz::TimeZone};
use trainer::{
    Account, Environment, FetchedGame, RatingChange, RatingPoint, ShownGames, Site, Speed, Trainer,
};

fn lichess(username: &str) -> Account {
    Account::new(Site::Lichess, username).unwrap()
}

struct Setup {
    _folder: tempfile::TempDir,
    database: PathBuf,
    calendar: Calendar,
}

impl Setup {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self {
            database: folder.path().join("progress.sqlite"),
            calendar: Calendar::starting_in_january(),
            _folder: folder,
        }
    }

    /// Today is 2026-01-30, and the player begins.
    fn open(&self) -> Trainer {
        self.calendar.open(&self.database)
    }
}

/// So many games, one each hour from `first`.
fn hourly(speed: Speed, count: i64, first: &str) -> Vec<FetchedGame> {
    let first: Timestamp = first.parse().unwrap();
    (0..count)
        .map(|hour| {
            fetched_game(
                speed,
                &(first + SignedDuration::from_hours(hour)).to_string(),
            )
        })
        .collect()
}

fn rated(ended_at: &str, rating: u32) -> FetchedGame {
    FetchedGame {
        rating: Some(rating),
        ..fetched_game(Speed::Rapid, ended_at)
    }
}

fn shown_games(trainer: &Trainer) -> ShownGames {
    trainer.dashboard().unwrap().shown.unwrap()
}

fn shown(trainer: &Trainer) -> (Account, Option<Speed>) {
    let shown = shown_games(trainer);
    (shown.account, shown.speed)
}

fn point(day: &str, rating: u32) -> RatingPoint {
    RatingPoint {
        day: day.into(),
        rating,
    }
}

#[test]
fn without_an_account_there_are_no_games_to_show() {
    let setup = Setup::new();
    drop(setup.open());
    setup.calendar.advance(3);
    let dashboard = setup.open().dashboard().unwrap();
    assert_eq!(dashboard.shown, None);
    assert_eq!(dashboard.accounts, []);
    assert_eq!(dashboard.began_on, "2026-01-30");
    assert_eq!(dashboard.today, "2026-02-02");
}

#[test]
fn without_games_the_first_account_is_shown() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    let expected = ShownGames {
        account: zoe,
        speed: None,
        speeds: vec![],
        rating: None,
        ratings: vec![],
        ratings_from: "2025-07-30".into(),
    };
    let dashboard = trainer.dashboard().unwrap();
    assert_eq!(dashboard.shown, Some(expected));
    assert_eq!(dashboard.accounts, trainer.your_games().unwrap().accounts);
}

#[test]
fn the_pair_with_the_most_games_of_the_last_year_is_shown_first() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    let blitz = hourly(Speed::Blitz, 5, "2026-01-20T10:00:00Z");
    check(&mut trainer, &zoe, blitz);
    assert_eq!(shown(&trainer), (zoe.clone(), Some(Speed::Blitz)));

    setup.calendar.advance(730);
    let rapid = hourly(Speed::Rapid, 3, "2028-01-20T10:00:00Z");
    check(&mut trainer, &adam, rapid);
    check(
        &mut trainer,
        &zoe,
        hourly(Speed::Bullet, 2, "2028-01-20T10:00:00Z"),
    );
    assert_eq!(shown(&trainer), (adam, Some(Speed::Rapid)));

    // Without any in the last year, all count.
    setup.calendar.advance(730);
    assert_eq!(shown(&trainer), (zoe, Some(Speed::Blitz)));
    let speeds = shown_games(&trainer).speeds;
    assert_eq!(speeds, [Speed::Bullet, Speed::Blitz]);
}

#[test]
fn the_choice_is_remembered() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    let mut games = hourly(Speed::Blitz, 1, "2026-01-20T10:00:00Z");
    games.extend(hourly(Speed::Rapid, 2, "2026-01-20T10:00:00Z"));
    check(&mut trainer, &zoe, games);
    trainer.set_shown(&zoe, Some(Speed::Blitz)).unwrap();
    drop(trainer);

    let mut trainer = setup.open();
    let more = hourly(Speed::Rapid, 9, "2026-01-21T10:00:00Z");
    check(&mut trainer, &adam, more);
    assert_eq!(shown(&trainer), (zoe.clone(), Some(Speed::Blitz)));

    trainer.set_shown(&zoe, None).unwrap();
    assert_eq!(shown(&trainer), (zoe, Some(Speed::Rapid)));
    trainer.set_shown(&adam, None).unwrap();
    assert_eq!(shown(&trainer), (adam, Some(Speed::Rapid)));
}

#[test]
fn an_account_the_player_does_not_have_cannot_be_chosen() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    trainer.set_shown(&adam, None).unwrap();
    trainer.set_shown(&lichess("bob"), None).unwrap();
    assert_eq!(shown(&trainer), (adam, None));
}

/// The ids of Accounts are used again.
#[test]
fn the_choice_goes_away_with_the_account() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam, bob) = (lichess("zoe"), lichess("adam"), lichess("bob"));
    trainer.add_account(&zoe).unwrap();
    trainer.set_shown(&zoe, Some(Speed::Blitz)).unwrap();
    trainer.remove_account(&zoe).unwrap();
    assert_eq!(trainer.dashboard().unwrap().shown, None);

    trainer.add_account(&adam).unwrap();
    trainer.add_account(&bob).unwrap();
    let mut games = hourly(Speed::Blitz, 1, "2026-01-20T10:00:00Z");
    games.extend(hourly(Speed::Rapid, 2, "2026-01-20T10:00:00Z"));
    check(&mut trainer, &adam, games);
    assert_eq!(shown(&trainer), (adam, Some(Speed::Rapid)));
    let more = hourly(Speed::Rapid, 3, "2026-01-20T10:00:00Z");
    check(&mut trainer, &bob, more);
    assert_eq!(shown(&trainer), (bob, Some(Speed::Rapid)));
}

#[test]
fn a_speed_without_games_gives_way() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    let rapid = hourly(Speed::Rapid, 1, "2026-01-20T10:00:00Z");
    check(&mut trainer, &zoe, rapid);
    let blitz = hourly(Speed::Blitz, 2, "2026-01-20T10:00:00Z");
    check(&mut trainer, &adam, blitz);
    trainer.set_shown(&zoe, Some(Speed::Blitz)).unwrap();
    assert_eq!(shown(&trainer), (zoe, Some(Speed::Rapid)));
}

#[test]
fn the_rating_is_from_before_the_player_began_and_now() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    setup.calendar.advance(5);
    // The first is on the day the player began, and the last has no rating.
    let mut games = hourly(Speed::Rapid, 61, "2026-01-30T08:00:00Z");
    games[0].rating = Some(850);
    games[59].rating = Some(938);
    check(&mut trainer, &zoe, games);
    let change = |before| RatingChange {
        before,
        now: 938,
        games: 61,
    };
    assert_eq!(shown_games(&trainer).rating, Some(change(850)));

    let unrated = fetched_game(Speed::Rapid, "2026-01-29T20:00:00Z");
    let other = FetchedGame {
        rating: Some(1200),
        ..fetched_game(Speed::Blitz, "2026-01-29T21:00:00Z")
    };
    let before = vec![
        rated("2026-01-20T10:00:00Z", 900),
        rated("2026-01-29T10:00:00Z", 864),
        unrated,
        other,
    ];
    setup.calendar.advance(1);
    check(&mut trainer, &zoe, before);
    let shown = shown_games(&trainer);
    assert_eq!(shown.rating, Some(change(864)));
    assert_eq!(shown.ratings_from, "2025-07-30");
    assert_eq!(shown.ratings[0], point("2026-01-20", 900));
}

#[test]
fn a_day_has_its_last_rating() {
    let setup = Setup::new();
    let clock = setup.calendar.environment(&setup.database).clock;
    let oslo = TimeZone::get("Europe/Oslo").unwrap();
    let mut trainer = Trainer::open(Environment {
        clock: Box::new(move || clock().with_time_zone(oslo.clone())),
        ..environment(&setup.database)
    })
    .unwrap();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    let at_once = |address: &str, rating| FetchedGame {
        address: address.into(),
        ..rated("2026-01-12T10:00:00Z", rating)
    };
    let games = vec![
        rated("2026-01-09T10:00:00Z", 800),
        // 23:30 and 00:30 in Oslo.
        rated("2026-01-09T22:30:00Z", 810),
        rated("2026-01-09T23:30:00Z", 820),
        at_once("b", 830),
        at_once("a", 840),
    ];
    check(&mut trainer, &zoe, games);
    let shown = shown_games(&trainer);
    let expected = [
        point("2026-01-09", 810),
        point("2026-01-10", 820),
        point("2026-01-12", 840),
    ];
    assert_eq!(shown.ratings, expected);
    assert_eq!(shown.rating.unwrap().now, 840);
}

#[test]
fn a_database_from_0_6_0_gets_a_dashboard() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    drop(trainer);
    back_to_0_6_0(&rusqlite::Connection::open(&setup.database).unwrap());

    let mut trainer = setup.open();
    assert_eq!(shown(&trainer), (zoe.clone(), None));
    let games = hourly(Speed::Rapid, 1, "2026-01-20T10:00:00Z");
    check(&mut trainer, &zoe, games);
    trainer.set_shown(&zoe, Some(Speed::Rapid)).unwrap();
    assert_eq!(shown(&trainer), (zoe, Some(Speed::Rapid)));
}
