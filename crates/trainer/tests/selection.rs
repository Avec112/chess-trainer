//! Which games the player has chosen for Turning Points.

mod common;

use std::path::Path;

use common::Calendar;
use trainer::{Account, ExerciseKind, Gain, Score, Selection, Site, Speed, Trainer, TurningPoint};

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
    let point = TurningPoint {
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
    };
    let ended_at = jiff::Timestamp::from_second(0).unwrap();
    trainer
        .save_gone_through(&account, ended_at, Speed::Blitz, &[point])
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
