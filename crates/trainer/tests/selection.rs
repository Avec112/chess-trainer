//! Which games the player has chosen for Turning Points.

mod common;

use std::path::Path;

use common::Calendar;
use jiff::{Timestamp, tz::TimeZone};
use trainer::{
    Account, Environment, ExerciseKind, Gain, Motif, MotifSummary, Score, Selection, Site, Speed,
    Trainer, TrainerError, TurningPoint, TurningPointsScreen,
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
            "INSERT INTO kept_month SELECT id, '2025-01' FROM account;
             INSERT INTO kept_game
             SELECT id, '2025-01', 0, 'blitz', 1, 'won', 'e4' FROM account;",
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
    connection
        .execute_batch(
            "INSERT INTO exercise_try (exercise_id, motif, tried_on, is_right, millis)
             SELECT CAST(id AS TEXT), 'your-games', '2026-01-01', 1, 0 FROM turning_point;
             INSERT INTO exercise_try (exercise_id, motif, tried_on, is_right, millis)
             VALUES ('a', 'mate-in-one', '2026-01-01', 1, 0);
             ALTER TABLE game_gone_through DROP COLUMN speed;
             ALTER TABLE account DROP COLUMN in_selection;
             ALTER TABLE account DROP COLUMN first_month;
             ALTER TABLE settings DROP COLUMN selection_speeds;
             ALTER TABLE settings DROP COLUMN selection_from;
             ALTER TABLE settings DROP COLUMN selection_to;
             DROP TABLE kept_month;
             DROP TABLE kept_game;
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
