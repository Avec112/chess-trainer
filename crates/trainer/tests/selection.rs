//! Which games the player has chosen for Turning Points.

mod common;

use std::path::Path;

use common::{Calendar, back_to_0_6_0, fetched_game as game};
use jiff::{SignedDuration, Timestamp, tz::TimeZone};
use trainer::{
    Account, Answer, Ask, Environment, ExerciseKind, FetchKind, FetchedGame, Gain, LichessAsk,
    Motif, MotifSummary, Score, Selection, Site, Speed, Trainer, TrainerError, TurningPoint,
    TurningPointsScreen, lichess_more,
};

const OWN: Motif = Motif::YourGames;

fn open(database: &Path) -> Trainer {
    let calendar = Calendar::starting_in_january();
    Trainer::open(calendar.environment(database)).unwrap()
}

fn lichess(username: &str) -> Account {
    Account::new(Site::Lichess, username).unwrap()
}

fn chess_com(username: &str) -> Account {
    Account::new(Site::ChessCom, username).unwrap()
}

fn selection(accounts: &[Account], speeds: &[Speed]) -> Selection {
    Selection {
        accounts: accounts.to_vec(),
        speeds: speeds.to_vec(),
        from_month: None,
        to_month: None,
    }
}

fn period(from: Option<&str>, to: Option<&str>) -> Selection {
    Selection {
        from_month: from.map(str::to_owned),
        to_month: to.map(str::to_owned),
        ..selection(&[], &[Speed::Bullet])
    }
}

#[test]
fn the_selection_starts_with_every_account_and_blitz_and_rapid() {
    let mut trainer = open(Path::new(":memory:"));
    let accounts = [lichess("zoe"), chess_com("adam")];
    for account in &accounts {
        trainer.add_account(account).unwrap();
    }
    let expected = selection(&accounts, &[Speed::Blitz, Speed::Rapid]);
    assert_eq!(trainer.selection().unwrap(), expected);
}

#[test]
fn the_selection_is_kept_when_the_app_is_opened_again() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = open(&database);
    trainer.add_account(&lichess("zoe")).unwrap();
    trainer.add_account(&lichess("adam")).unwrap();
    let chosen = Selection {
        accounts: vec![lichess("adam")],
        ..period(Some("2024-03"), Some("2025-06"))
    };
    assert!(trainer.set_selection(&chosen).unwrap());
    drop(trainer);
    assert_eq!(open(&database).selection().unwrap(), chosen);
}

#[test]
fn a_new_account_is_ticked_and_a_removed_one_is_gone() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = open(&database);
    trainer.add_account(&lichess("zoe")).unwrap();
    assert!(trainer.set_selection(&selection(&[], &[])).unwrap());
    assert_eq!(trainer.selection().unwrap(), selection(&[], &[]));

    trainer.add_account(&lichess("adam")).unwrap();
    assert_eq!(trainer.selection().unwrap().accounts, [lichess("adam")]);

    // What is kept of the games of an Account goes with it.
    let connection = rusqlite::Connection::open(&database).unwrap();
    connection
        .execute_batch(
            "INSERT INTO kept_month SELECT id, '2025-01', 1, NULL FROM account;
             INSERT INTO kept_game
             SELECT id, 'https://example.test/', '2025-01', 0, 'blitz', 1, 'won', 'other',
                    NULL, NULL, NULL, 'e4' FROM account;",
        )
        .unwrap();
    trainer.remove_account(&lichess("adam")).unwrap();
    assert_eq!(trainer.selection().unwrap().accounts, []);
    for table in ["kept_month", "kept_game"] {
        let query = format!("SELECT count(*) FROM {table}");
        let rows: u32 = connection.query_row(&query, (), |row| row.get(0)).unwrap();
        assert_eq!(rows, 1, "{table}: only zoe's");
    }
}

#[test]
fn a_period_that_makes_no_sense_is_refused() {
    let mut trainer = open(Path::new(":memory:"));
    let before = trainer.selection().unwrap();
    for (from, to) in [
        (Some("2024-13"), None),
        (Some("March"), None),
        (None, Some("2024-3")),
        (Some("2025-06"), Some("2024-03")),
    ] {
        assert!(!trainer.set_selection(&period(from, to)).unwrap());
        assert_eq!(trainer.selection().unwrap(), before);
    }
    let one_month = period(Some("2025-06"), Some("2025-06"));
    assert!(trainer.set_selection(&one_month).unwrap());
    assert_eq!(trainer.selection().unwrap(), one_month);
}

#[test]
fn an_unknown_account_and_a_speed_named_twice_are_left_out() {
    let mut trainer = open(Path::new(":memory:"));
    trainer.add_account(&lichess("zoe")).unwrap();
    let chosen = selection(
        &[lichess("unknown"), lichess("ZOE")],
        &[Speed::Daily, Speed::Bullet, Speed::Daily],
    );
    assert!(trainer.set_selection(&chosen).unwrap());
    let expected = selection(&[lichess("zoe")], &[Speed::Bullet, Speed::Daily]);
    assert_eq!(trainer.selection().unwrap(), expected);
}

#[test]
fn games_gone_through_before_they_had_a_speed_are_removed() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = open(&database);
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    let ended_at = jiff::Timestamp::from_second(0).unwrap();
    trainer
        .save_gone_through(&account, ended_at, Speed::Blitz, &[point()])
        .unwrap();
    drop(trainer);

    // The database as it was before.
    let connection = rusqlite::Connection::open(&database).unwrap();
    back_to_0_6_0(&connection);
    connection
        .execute_batch(
            "INSERT INTO exercise_try (exercise_id, motif, tried_on, is_right, millis)
             SELECT CAST(id AS TEXT), 'your-games', '2026-01-01', 1, 0 FROM turning_point;
             INSERT INTO exercise_try (exercise_id, motif, tried_on, is_right, millis)
             VALUES ('a', 'mate-in-one', '2026-01-01', 1, 0);
             ALTER TABLE game_gone_through DROP COLUMN speed;
             ALTER TABLE account DROP COLUMN in_selection;
             ALTER TABLE account DROP COLUMN first_month;
             DROP TABLE line_try;
             ALTER TABLE settings DROP COLUMN began_on;
             ALTER TABLE account DROP COLUMN counted_with;
             ALTER TABLE settings DROP COLUMN against_e4;
             ALTER TABLE settings DROP COLUMN selection_speeds;
             ALTER TABLE settings DROP COLUMN selection_from;
             ALTER TABLE settings DROP COLUMN selection_to;
             ALTER TABLE settings DROP COLUMN engine_cores;
             DROP TABLE kept_month;
             DROP TABLE kept_game;
             ALTER TABLE settings DROP COLUMN dark_theme;
             ALTER TABLE settings DROP COLUMN light_theme;
             ALTER TABLE settings DROP COLUMN mode;
             PRAGMA user_version = 21;",
        )
        .unwrap();

    let trainer = open(&database);
    let screen = trainer.turning_points().unwrap();
    assert_eq!((screen.games, screen.turning_points.len()), (0, 0));
    let mut query = connection
        .prepare("SELECT motif FROM exercise_try")
        .unwrap();
    let tries: Vec<String> = query
        .query_map((), |row| row.get(0))
        .unwrap()
        .collect::<Result<_, _>>()
        .unwrap();
    assert_eq!(tries, ["mate-in-one"]);
    let expected = selection(&[account], &[Speed::Blitz, Speed::Rapid]);
    assert_eq!(trainer.selection().unwrap(), expected);
}

#[test]
fn an_account_is_read_only_with_a_username_a_site_allows() {
    let read = |username: &str| {
        toml::from_str::<Account>(&format!("site = 'lichess'\nusername = '{username}'"))
    };
    assert_eq!(read("zoe").unwrap(), lichess("zoe"));
    assert!(read("zoe/../admin").is_err());
}

/// A move that allows mate in one, which is an Exercise.
fn point() -> TurningPoint {
    TurningPoint {
        move_number: 3,
        start: "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 2 3".into(),
        opponent_move: Some("d1h5".into()),
        played: "g8f6".into(),
        best_line: vec!["g7g6".into(), "h5f3".into(), "g8f6".into()],
        answer_line: vec!["h5f7".into()],
        chance_before: 47,
        chance_after: 0,
        score_before: Some(Score::Pawns(-30)),
        score_after: Some(Score::Mate(-1)),
        missed: false,
        gain: Some(Gain::MateInOne),
        exercise: Some(ExerciseKind::Answer),
    }
}

fn gone_through(trainer: &mut Trainer, account: &Account, speed: Speed, ended_at: &str) {
    let ended_at: Timestamp = ended_at.parse().unwrap();
    trainer
        .save_gone_through(account, ended_at, speed, &[point()])
        .unwrap();
}

/// A blitz and a bullet game of `zoe`, and a rapid game of `other`.
fn with_three_games() -> Trainer {
    let mut trainer = open(Path::new(":memory:"));
    let (zoe, other) = (lichess("zoe"), lichess("other"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&other).unwrap();
    gone_through(&mut trainer, &zoe, Speed::Blitz, "2026-01-09T10:00:00Z");
    gone_through(&mut trainer, &zoe, Speed::Bullet, "2026-01-12T10:00:00Z");
    gone_through(&mut trainer, &other, Speed::Rapid, "2025-12-20T10:00:00Z");
    trainer
}

/// Both Accounts of `with_three_games`, with these Speeds.
fn both(speeds: &[Speed]) -> Selection {
    selection(&[lichess("zoe"), lichess("other")], speeds)
}

fn choose(trainer: &mut Trainer, chosen: &Selection) -> TurningPointsScreen {
    assert!(trainer.set_selection(chosen).unwrap());
    trainer.turning_points().unwrap()
}

/// The days of the games that have their Turning Point shown.
fn days(screen: &TurningPointsScreen) -> Vec<&str> {
    let days: Vec<_> = screen.turning_points.iter().map(|it| &*it.day).collect();
    assert_eq!(screen.games, days.len());
    days
}

#[test]
fn the_page_shows_only_the_games_in_the_selection() {
    let mut trainer = with_three_games();
    let screen = trainer.turning_points().unwrap();
    assert_eq!(days(&screen), ["2026-01-09", "2025-12-20"]);
    assert_eq!(screen.first_day.as_deref(), Some("2025-12-20"));
    assert_eq!(screen.last_day.as_deref(), Some("2026-01-09"));
    assert_eq!(screen.selection, both(&[Speed::Blitz, Speed::Rapid]));

    let screen = choose(&mut trainer, &both(&[Speed::Bullet]));
    assert_eq!(days(&screen), ["2026-01-12"]);
    let without_zoe = selection(&[lichess("other")], &[Speed::Blitz, Speed::Rapid]);
    assert_eq!(days(&choose(&mut trainer, &without_zoe)), ["2025-12-20"]);
    let from = Selection {
        from_month: Some("2026-01".into()),
        ..both(&[Speed::Blitz, Speed::Rapid])
    };
    assert_eq!(days(&choose(&mut trainer, &from)), ["2026-01-09"]);
    let to = Selection {
        to_month: Some("2025-12".into()),
        ..both(&[Speed::Blitz, Speed::Rapid])
    };
    assert_eq!(days(&choose(&mut trainer, &to)), ["2025-12-20"]);
}

#[test]
fn what_comes_back_counts_the_games_in_the_selection() {
    let mut trainer = open(Path::new(":memory:"));
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    for day in 1..=3 {
        for (speed, hour) in [(Speed::Blitz, 10), (Speed::Bullet, 11)] {
            let ended_at = format!("2026-01-0{day}T{hour}:00:00Z");
            gone_through(&mut trainer, &zoe, speed, &ended_at);
        }
    }
    let screen = choose(&mut trainer, &selection(&[zoe], &[Speed::Blitz]));
    let [advice] = &screen.advice[..] else {
        panic!("one thing returns");
    };
    assert_eq!((advice.games, advice.of_games), (3, 3));
}

fn own(trainer: &Trainer) -> MotifSummary {
    let summary = trainer.exercises_screen().unwrap().motifs.pop().unwrap();
    assert_eq!(summary.motif, OWN);
    summary
}

#[test]
fn exercises_from_the_games_follow_the_selection() {
    let mut trainer = with_three_games();
    assert_eq!(own(&trainer).total, 2);
    trainer.start_exercises(Some(OWN)).unwrap().unwrap();
    trainer.play_exercise_move("h5", "f7", 0).unwrap();
    assert_eq!(own(&trainer).solved, 1);

    choose(&mut trainer, &both(&[Speed::Bullet]));
    assert_eq!(own(&trainer).total, 1);
    choose(&mut trainer, &both(&[Speed::Blitz, Speed::Rapid]));
    assert_eq!((own(&trainer).total, own(&trainer).solved), (2, 1));
}

#[test]
fn a_session_from_the_games_ends_when_the_selection_changes() {
    let mut trainer = with_three_games();
    trainer.start_exercises(Some(OWN)).unwrap().unwrap();
    choose(&mut trainer, &both(&[Speed::Bullet]));
    assert!(matches!(
        trainer.next_exercise(),
        Err(TrainerError::NoSession)
    ));
}

#[test]
fn a_game_is_in_the_month_it_ended_where_the_player_is() {
    let zone = TimeZone::get("Europe/Oslo").unwrap();
    let now = jiff::civil::date(2026, 2, 15).to_zoned(zone).unwrap();
    let mut trainer = Trainer::open(Environment {
        clock: Box::new(move || now.clone()),
        seed: 1,
        database: ":memory:".into(),
    })
    .unwrap();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    // The first of February in Oslo.
    gone_through(&mut trainer, &zoe, Speed::Blitz, "2026-01-31T23:30:00Z");
    for (from, to, games) in [(Some("2026-02"), None, 1), (None, Some("2026-01"), 0)] {
        let chosen = Selection {
            accounts: vec![zoe.clone()],
            speeds: vec![Speed::Blitz],
            ..period(from, to)
        };
        assert_eq!(choose(&mut trainer, &chosen).games, games);
        assert_eq!(own(&trainer).total, games);
    }
}

#[test]
fn the_slider_starts_at_the_earliest_first_month_that_is_known() {
    let mut trainer = with_three_games();
    let (zoe, other) = (lichess("zoe"), lichess("other"));
    let screen = trainer.turning_points().unwrap();
    assert_eq!(screen.first_month, None);
    assert_eq!(screen.this_month, "2026-01");

    trainer.set_first_month(&zoe, "2021-03").unwrap();
    trainer.set_first_month(&other, "2019-11").unwrap();
    assert_eq!(
        trainer.first_month(&other).unwrap().as_deref(),
        Some("2019-11")
    );
    let screen = trainer.turning_points().unwrap();
    assert_eq!(screen.first_month.as_deref(), Some("2019-11"));
    let screen = choose(&mut trainer, &selection(&[zoe], &[Speed::Blitz]));
    assert_eq!(screen.first_month.as_deref(), Some("2021-03"));
}

fn time(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// A blitz game at noon on each of these days of a month.
fn blitz_games(month: &str, days: std::ops::RangeInclusive<u32>) -> Vec<FetchedGame> {
    days.map(|day| game(Speed::Blitz, &format!("{month}-{day:02}T12:00:00Z")))
        .collect()
}

/// A Trainer at noon on 30 January 2026 with this one Account.
fn with_account(account: &Account) -> (Calendar, Trainer) {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    trainer.add_account(account).unwrap();
    (calendar, trainer)
}

/// The Selection a player starts with, for this one Account.
fn starting(account: &Account) -> Selection {
    selection(std::slice::from_ref(account), &[Speed::Blitz, Speed::Rapid])
}

fn months(names: &[&str]) -> Vec<String> {
    names.iter().map(|&name| name.to_owned()).collect()
}

fn next_month(
    trainer: &Trainer,
    account: &Account,
    chosen: &Selection,
    listed: &[String],
    fetched: &[&str],
) -> Option<String> {
    trainer
        .next_month(account, chosen, listed, &months(fetched))
        .unwrap()
}

#[test]
fn a_run_takes_the_twenty_newest_that_are_not_gone_through() {
    let zoe = lichess("zoe");
    let (_, mut trainer) = with_account(&zoe);
    let mut games = blitz_games("2026-01", 1..=25);
    for day in 23..=25 {
        let ended_at = format!("2026-01-{day}T12:00:00Z");
        gone_through(&mut trainer, &zoe, Speed::Blitz, &ended_at);
    }
    games.push(game(Speed::Bullet, "2026-01-26T12:00:00Z"));
    let taken = trainer
        .to_go_through(&zoe, &starting(&zoe), games.clone())
        .unwrap();
    let mut expected = blitz_games("2026-01", 3..=22);
    expected.reverse();
    assert_eq!(taken, expected);

    let unticked = selection(&[], &[Speed::Blitz]);
    assert_eq!(trainer.to_go_through(&zoe, &unticked, games).unwrap(), []);
}

#[test]
fn lichess_is_asked_for_twenty_more_than_are_gone_through() {
    let zoe = lichess("zoe");
    let (_, mut trainer) = with_account(&zoe);
    gone_through(&mut trainer, &zoe, Speed::Blitz, "2025-12-31T23:59:59Z");
    gone_through(&mut trainer, &zoe, Speed::Blitz, "2026-01-01T00:00:00Z");
    gone_through(&mut trainer, &zoe, Speed::Bullet, "2026-01-02T00:00:00Z");
    let ask = trainer.lichess_ask(&zoe, &starting(&zoe)).unwrap();
    let expected = LichessAsk {
        speeds: vec![Speed::Blitz, Speed::Rapid],
        since: None,
        until: None,
        most_games: 22,
    };
    assert_eq!(ask, expected);

    let january = Selection {
        from_month: Some("2026-01".into()),
        to_month: Some("2026-01".into()),
        ..starting(&zoe)
    };
    let expected = LichessAsk {
        since: Some(time("2026-01-01T00:00:00Z")),
        until: Some(time("2026-01-31T23:59:59.999Z")),
        most_games: 21,
        ..expected
    };
    assert_eq!(trainer.lichess_ask(&zoe, &january).unwrap(), expected);

    // Gone through, but it ended after the end of the period.
    gone_through(&mut trainer, &zoe, Speed::Blitz, "2026-02-01T00:00:00Z");
    assert_eq!(trainer.lichess_ask(&zoe, &january).unwrap(), expected);
}

#[test]
fn lichess_is_asked_for_more_when_the_answer_is_full_and_too_few_are_new() {
    assert_eq!(lichess_more(22, 22, 17), Some(25));
    assert_eq!(lichess_more(22, 21, 5), None);
    assert_eq!(lichess_more(22, 22, 20), None);
    assert_eq!(lichess_more(20, 20, 0), Some(40));
}

const FOUR_MONTHS: [&str; 4] = ["2025-10", "2025-11", "2025-12", "2026-01"];

/// `adam`, with 5 blitz games kept of January and 15 of December.
fn with_twenty_kept() -> (Account, Calendar, Trainer) {
    let adam = chess_com("adam");
    let (calendar, mut trainer) = with_account(&adam);
    let (chosen, listed) = (starting(&adam), months(&FOUR_MONTHS));
    let next = next_month(&trainer, &adam, &chosen, &listed, &[]);
    assert_eq!(next.as_deref(), Some("2026-01"));
    trainer
        .keep_month(&adam, "2026-01", &blitz_games("2026-01", 1..=5))
        .unwrap();
    let next = next_month(&trainer, &adam, &chosen, &listed, &["2026-01"]);
    assert_eq!(next.as_deref(), Some("2025-12"));
    trainer
        .keep_month(&adam, "2025-12", &blitz_games("2025-12", 1..=15))
        .unwrap();
    (adam, calendar, trainer)
}

#[test]
fn chess_com_is_asked_for_one_month_at_a_time_until_there_are_twenty() {
    let (adam, _, trainer) = with_twenty_kept();
    let (chosen, listed) = (starting(&adam), months(&FOUR_MONTHS));
    let fetched = ["2026-01", "2025-12"];
    assert_eq!(
        next_month(&trainer, &adam, &chosen, &listed, &fetched),
        None
    );
    let mut expected = blitz_games("2025-12", 1..=15);
    expected.extend(blitz_games("2026-01", 1..=5));
    expected.reverse();
    assert_eq!(
        trainer.kept_to_go_through(&adam, &chosen).unwrap(),
        expected
    );
}

#[test]
fn a_month_that_is_over_is_fetched_once() {
    let (adam, _, mut trainer) = with_twenty_kept();
    let (chosen, listed) = (starting(&adam), months(&FOUR_MONTHS));
    let next = next_month(&trainer, &adam, &chosen, &listed, &[]);
    assert_eq!(next.as_deref(), Some("2026-01"));
    assert_eq!(
        next_month(&trainer, &adam, &chosen, &listed, &["2026-01"]),
        None
    );
    for game in trainer.kept_to_go_through(&adam, &chosen).unwrap() {
        trainer
            .save_gone_through(&adam, game.ended_at, game.speed, &[])
            .unwrap();
    }
    let next = next_month(&trainer, &adam, &chosen, &listed, &["2026-01"]);
    assert_eq!(next.as_deref(), Some("2025-11"));
}

#[test]
fn a_month_is_kept_for_good_two_days_after_it_ended() {
    let adam = chess_com("adam");
    let (calendar, mut trainer) = with_account(&adam);
    let (chosen, listed) = (starting(&adam), months(&["2026-01"]));
    calendar.advance(3);
    trainer.keep_month(&adam, "2026-01", &[]).unwrap();
    let next = next_month(&trainer, &adam, &chosen, &listed, &[]);
    assert_eq!(next.as_deref(), Some("2026-01"));
    calendar.advance(1);
    trainer.keep_month(&adam, "2026-01", &[]).unwrap();
    assert_eq!(next_month(&trainer, &adam, &chosen, &listed, &[]), None);
}

#[test]
fn the_games_of_a_month_take_the_place_of_those_kept() {
    let adam = chess_com("adam");
    let (_, mut trainer) = with_account(&adam);
    let games = blitz_games("2026-01", 1..=3);
    trainer.keep_month(&adam, "2026-01", &games[..2]).unwrap();
    trainer.keep_month(&adam, "2026-01", &games[1..]).unwrap();
    let kept = trainer.kept_to_go_through(&adam, &starting(&adam)).unwrap();
    assert_eq!(kept, [games[2].clone(), games[1].clone()]);
}

#[test]
fn a_run_gives_up_after_24_months_and_goes_on_from_there_the_next_time() {
    let adam = chess_com("adam");
    let (_, mut trainer) = with_account(&adam);
    let chosen = starting(&adam);
    // From August 2023 to January 2026.
    let listed: Vec<String> = (7..37)
        .map(|month| format!("{}-{:02}", 2023 + month / 12, month % 12 + 1))
        .collect();
    let mut fetched = Vec::new();
    for _ in 0..24 {
        let month = trainer
            .next_month(&adam, &chosen, &listed, &fetched)
            .unwrap()
            .unwrap();
        let bullet = game(Speed::Bullet, &format!("{month}-01T12:00:00Z"));
        trainer.keep_month(&adam, &month, &[bullet]).unwrap();
        fetched.push(month);
    }
    let next = trainer.next_month(&adam, &chosen, &listed, &fetched);
    assert_eq!(next.unwrap(), None);

    let next = next_month(&trainer, &adam, &chosen, &listed, &[]);
    assert_eq!(next.as_deref(), Some("2026-01"));
    let next = next_month(&trainer, &adam, &chosen, &listed, &["2026-01"]);
    assert_eq!(next.as_deref(), Some("2024-01"));
}

#[test]
fn only_the_months_of_the_period_are_asked_for() {
    let adam = chess_com("adam");
    let (_, trainer) = with_account(&adam);
    let chosen = Selection {
        from_month: Some("2025-11".into()),
        to_month: Some("2025-12".into()),
        ..starting(&adam)
    };
    let listed = months(&FOUR_MONTHS);
    let next = next_month(&trainer, &adam, &chosen, &listed, &[]);
    assert_eq!(next.as_deref(), Some("2025-12"));
    let next = next_month(&trainer, &adam, &chosen, &listed, &["2025-12"]);
    assert_eq!(next.as_deref(), Some("2025-11"));
    let fetched = ["2025-12", "2025-11"];
    assert_eq!(
        next_month(&trainer, &adam, &chosen, &listed, &fetched),
        None
    );
}

#[test]
fn removing_the_account_removes_what_is_kept() {
    let adam = chess_com("adam");
    let (calendar, mut trainer) = with_account(&adam);
    calendar.advance(10);
    trainer.set_first_month(&adam, "2026-01").unwrap();
    trainer
        .keep_month(&adam, "2026-01", &blitz_games("2026-01", 1..=3))
        .unwrap();
    trainer.remove_account(&adam).unwrap();
    trainer.add_account(&adam).unwrap();
    let chosen = starting(&adam);
    assert_eq!(trainer.kept_to_go_through(&adam, &chosen).unwrap(), []);
    let listed = months(&["2026-01"]);
    let next = next_month(&trainer, &adam, &chosen, &listed, &[]);
    assert_eq!(next.as_deref(), Some("2026-01"));
    assert_eq!(trainer.first_month(&adam).unwrap(), None);
}

#[test]
fn chess_com_is_asked_for_no_month_of_an_account_that_is_removed() {
    let adam = chess_com("adam");
    let (_, mut trainer) = with_account(&adam);
    let chosen = starting(&adam);
    trainer.remove_account(&adam).unwrap();
    let listed = months(&FOUR_MONTHS);
    assert_eq!(next_month(&trainer, &adam, &chosen, &listed, &[]), None);
}

#[test]
fn chess_com_is_asked_for_no_month_when_it_has_no_speed_that_is_ticked() {
    let adam = chess_com("adam");
    let (_, trainer) = with_account(&adam);
    let listed = months(&FOUR_MONTHS);
    let next = |speeds: &[Speed]| {
        let chosen = selection(std::slice::from_ref(&adam), speeds);
        next_month(&trainer, &adam, &chosen, &listed, &[])
    };
    assert_eq!(next(&[Speed::Classical]), None);
    let both = next(&[Speed::Classical, Speed::Daily]);
    assert_eq!(both.as_deref(), Some("2026-01"));
}

#[test]
fn a_classical_game_is_read_back_as_classical() {
    let adam = chess_com("adam");
    let (_, mut trainer) = with_account(&adam);
    let chosen = selection(std::slice::from_ref(&adam), &[Speed::Classical]);
    let games = [game(Speed::Classical, "2026-01-09T10:00:00Z")];
    trainer.keep_month(&adam, "2026-01", &games).unwrap();
    assert_eq!(
        trainer.kept_to_go_through(&adam, &chosen).unwrap(),
        games.clone()
    );
    gone_through(
        &mut trainer,
        &adam,
        Speed::Classical,
        "2026-01-10T10:00:00Z",
    );
    assert_eq!(choose(&mut trainer, &chosen).games, 1);
}

/// Where the unbroken period of `with_games_from_june` starts.
const JUNE: &str = "2025-06-01T00:00:00Z";

/// An Account with games of June 2025 and later. Its first fetch was broken off
/// there, and it has played since 2020.
fn with_games_from_june(account: &Account, games: &[FetchedGame]) -> (Calendar, Trainer) {
    let (calendar, mut trainer) = with_account(account);
    let fetching = trainer.start_game_fetch(account, FetchKind::Check);
    let mut fetching = fetching.unwrap().unwrap();
    while let Some(ask) = fetching.next().cloned() {
        let answer = match &ask {
            Ask::Joined => Answer::Joined(Some(time("2020-01-15T12:00:00Z"))),
            Ask::Lichess(_) => Answer::Lichess {
                games: games.to_vec(),
                lines: 250,
                oldest_start: Some(time(JUNE)),
            },
            Ask::Months => {
                let months = (2020..2026).flat_map(|year| (1..=12).map(move |month| (year, month)));
                let months = months.map(|(year, month)| format!("{year}-{month:02}"));
                Answer::Months(months.filter(|month| &**month <= "2026-01").collect())
            }
            Ask::Month { month, .. } => {
                let mut games = games.to_vec();
                games.retain(|game| game.ended_at.to_string().starts_with(month));
                Answer::Month { games, etag: None }
            }
        };
        trainer.take_answer(&mut fetching, answer).unwrap();
        if matches!(&ask, Ask::Lichess(_))
            || matches!(&ask, Ask::Month { month, .. } if month == "2025-06")
        {
            break;
        }
    }
    (calendar, trainer)
}

fn from(month: &str, account: &Account) -> Selection {
    Selection {
        from_month: Some(month.into()),
        ..starting(account)
    }
}

#[test]
fn a_run_goes_further_back_only_when_the_selection_does() {
    for account in [lichess("zoe"), chess_com("adam")] {
        let few = blitz_games("2025-06", 1..=19);
        let (_, mut trainer) = with_games_from_june(&account, &few);
        let reaches = |trainer: &Trainer, chosen: &Selection| {
            trainer.reaches_further(&account, chosen).unwrap()
        };
        assert!(reaches(&trainer, &from("2025-03", &account)));
        assert!(reaches(&trainer, &starting(&account)), "no limit");
        assert!(!reaches(&trainer, &from("2025-06", &account)));
        assert!(!reaches(&trainer, &from("2025-07", &account)));

        // The Account does not go further back itself.
        trainer.set_first_month(&account, "2025-06").unwrap();
        assert!(!reaches(&trainer, &starting(&account)));

        let enough = blitz_games("2025-06", 1..=20);
        let (_, mut trainer) = with_games_from_june(&account, &enough);
        assert!(!reaches(&trainer, &starting(&account)));
        let bullet = selection(std::slice::from_ref(&account), &[Speed::Bullet]);
        assert!(reaches(&trainer, &bullet));
        gone_through(&mut trainer, &account, Speed::Blitz, "2025-06-20T12:00:00Z");
        assert!(reaches(&trainer, &starting(&account)));
        trainer.remove_account(&account).unwrap();
        assert!(!reaches(&trainer, &starting(&account)));
    }
}

#[test]
fn a_run_reaches_further_when_nothing_is_kept() {
    // The first fetch failed.
    let zoe = lichess("zoe");
    let (_, trainer) = with_account(&zoe);
    assert!(trainer.reaches_further(&zoe, &starting(&zoe)).unwrap());
    let last_year = from("2025-03", &zoe);
    assert!(trainer.reaches_further(&zoe, &last_year).unwrap());
}

#[test]
fn games_beyond_a_gap_are_not_enough_for_a_run() {
    let adam = chess_com("adam");
    let (_, mut trainer) = with_games_from_june(&adam, &blitz_games("2025-06", 1..=5));
    let march = blitz_games("2025-03", 1..=20);
    trainer.keep_month(&adam, "2025-03", &march).unwrap();
    // April and May have newer games.
    assert!(trainer.reaches_further(&adam, &starting(&adam)).unwrap());
}

#[test]
fn lichess_is_asked_for_what_is_before_the_kept_games() {
    let zoe = lichess("zoe");
    let (_, mut trainer) = with_games_from_june(&zoe, &blitz_games("2025-06", 1..=2));
    gone_through(&mut trainer, &zoe, Speed::Blitz, "2025-06-02T12:00:00Z");
    gone_through(&mut trainer, &zoe, Speed::Blitz, "2025-05-02T12:00:00Z");
    let ask = trainer.lichess_ask(&zoe, &from("2025-03", &zoe)).unwrap();
    let before_june = Some(time(JUNE) - SignedDuration::from_millis(1));
    assert_eq!(ask.since, Some(time("2025-03-01T00:00:00Z")));
    assert_eq!((ask.until, ask.most_games), (before_june, 21));

    let to_april = Selection {
        to_month: Some("2025-04".into()),
        ..starting(&zoe)
    };
    let ask = trainer.lichess_ask(&zoe, &to_april).unwrap();
    assert_eq!(ask.until, Some(time("2025-04-30T23:59:59.999Z")));
    assert_eq!(ask.most_games, 20);
}

#[test]
fn no_month_of_the_unbroken_period_is_asked_for_in_a_run() {
    let adam = chess_com("adam");
    let (_, trainer) = with_games_from_june(&adam, &blitz_games("2025-06", 1..=2));
    let listed = months(&["2025-04", "2025-05", "2025-06", "2025-12", "2026-01"]);
    let next = next_month(&trainer, &adam, &starting(&adam), &listed, &[]);
    assert_eq!(next.as_deref(), Some("2025-05"));
    let june = from("2025-06", &adam);
    assert_eq!(next_month(&trainer, &adam, &june, &listed, &[]), None);
}

#[test]
fn a_run_takes_the_kept_games_and_the_fetched_ones_together() {
    let zoe = lichess("zoe");
    let kept = blitz_games("2025-06", 1..=2);
    let (_, trainer) = with_games_from_june(&zoe, &kept);
    let older = blitz_games("2025-05", 1..=1);
    // A game is the same at the same address, whatever is said of its end.
    let again = FetchedGame {
        address: kept[0].address.clone(),
        ..older[0].clone()
    };
    let fetched = vec![again, older[0].clone()];
    let taken = trainer.to_go_through(&zoe, &starting(&zoe), fetched);
    let expected = [kept[1].clone(), kept[0].clone(), older[0].clone()];
    assert_eq!(taken.unwrap(), expected);
}

#[test]
fn months_a_run_fetches_do_not_stretch_the_unbroken_period() {
    let adam = chess_com("adam");
    let (calendar, mut trainer) = with_games_from_june(&adam, &[]);
    trainer
        .keep_month(&adam, "2025-05", &blitz_games("2025-05", 1..=3))
        .unwrap();
    // June still has none before it: May is asked about, not taken for kept.
    assert!(
        trainer
            .reaches_further(&adam, &from("2025-05", &adam))
            .unwrap()
    );
    calendar.advance_minutes(10);
    let older = trainer.start_game_fetch(&adam, FetchKind::Older).unwrap();
    let mut older = older.unwrap();
    let listed = months(&["2024-05", "2024-06", "2025-04", "2025-05", "2025-06"]);
    trainer
        .take_answer(&mut older, Answer::Months(listed))
        .unwrap();
    let mut asked = vec![];
    while let Some(Ask::Month { month, .. }) = older.next().cloned() {
        asked.push(month);
        trainer.take_answer(&mut older, Answer::Unchanged).unwrap();
    }
    // The 12 months before June, without May, which is kept for good.
    assert_eq!(asked, ["2025-04", "2024-06"]);
}
