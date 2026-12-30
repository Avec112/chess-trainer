//! Your Games, from the games that are kept.

mod common;

use std::path::PathBuf;

use common::{Calendar, back_to_0_6_0, check, environment, fetched_game};
use trainer::{
    Account, Answer, Ask, FetchKind, FetchedGame, GameResult, KeptAccount, Selection, Side, Site,
    Speed, Trainer,
};

fn lichess(username: &str) -> Account {
    Account::new(Site::Lichess, username).unwrap()
}

fn chess_com(username: &str) -> Account {
    Account::new(Site::ChessCom, username).unwrap()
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

    /// Today is 2026-01-30.
    fn open(&self) -> Trainer {
        self.calendar.open(&self.database)
    }
}

fn accounts(trainer: &Trainer) -> Vec<KeptAccount> {
    trainer.your_games().unwrap().accounts
}

fn counted(trainer: &Trainer) -> u32 {
    trainer.your_games().unwrap().report.games
}

#[test]
fn the_report_counts_the_games_of_the_selection() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    for account in [&zoe, &adam] {
        trainer.add_account(account).unwrap();
    }
    let games = vec![
        fetched_game(Speed::Blitz, "2026-01-09T10:00:00Z"),
        fetched_game(Speed::Rapid, "2025-12-31T23:59:59Z"),
        fetched_game(Speed::Rapid, "2026-01-01T00:00:00Z"),
        fetched_game(Speed::Bullet, "2026-01-10T10:00:00Z"),
    ];
    check(&mut trainer, &zoe, games.clone());
    check(&mut trainer, &adam, games);
    let selection = Selection {
        accounts: vec![zoe.clone()],
        speeds: vec![Speed::Blitz, Speed::Rapid],
        from_month: Some("2026-01".into()),
        to_month: None,
    };
    trainer.set_selection(&selection).unwrap();
    trainer.set_first_month(&zoe, "2021-03").unwrap();
    trainer.set_first_month(&adam, "2019-03").unwrap();

    let yours = trainer.your_games().unwrap();
    assert_eq!(yours.report.games, 2);
    assert_eq!(yours.selection, selection);
    assert_eq!(yours.first_month.as_deref(), Some("2021-03"));
    assert_eq!(yours.this_month, "2026-01");
    let kept = |account| KeptAccount {
        account,
        games: 4,
        kept_from: Some("2025-01-30".into()),
        checked_days_ago: Some(0),
        is_kept_up_to_date: false,
        can_fetch_older: true,
        check_opens_in: 10,
        older_opens_in: 0,
    };
    let first = KeptAccount {
        is_kept_up_to_date: true,
        ..kept(zoe)
    };
    assert_eq!(yours.accounts, [first, kept(adam)]);
}

/// Months that Turning Points fetched may have newer games before them.
#[test]
fn games_before_the_unbroken_period_do_not_count() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = chess_com("zoe");
    trainer.add_account(&zoe).unwrap();
    let old = [fetched_game(Speed::Blitz, "2024-05-09T10:00:00Z")];
    trainer.keep_month(&zoe, "2024-05", &old).unwrap();
    assert_eq!((counted(&trainer), accounts(&trainer)[0].games), (0, 0));

    let new = fetched_game(Speed::Blitz, "2026-01-09T10:00:00Z");
    check(&mut trainer, &zoe, vec![new]);
    assert_eq!((counted(&trainer), accounts(&trainer)[0].games), (1, 1));
}

/// Months go by the clock of the site on Chess.com, here ahead of the player.
#[test]
fn the_period_from_chess_com_starts_with_a_whole_month() {
    let setup = Setup::new();
    let clock = setup.calendar.environment(&setup.database).clock;
    let west = jiff::tz::TimeZone::fixed(jiff::tz::offset(-5));
    let environment = trainer::Environment {
        clock: Box::new(move || clock().with_time_zone(west.clone())),
        ..environment(&setup.database)
    };
    let mut trainer = Trainer::open(environment).unwrap();
    let zoe = chess_com("zoe");
    trainer.add_account(&zoe).unwrap();
    check(&mut trainer, &zoe, vec![]);
    assert_eq!(
        accounts(&trainer)[0].kept_from.as_deref(),
        Some("2025-01-01")
    );
}

#[test]
fn an_account_that_is_not_fetched_says_so() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    let yours = trainer.your_games().unwrap();
    let nothing = KeptAccount {
        account: zoe,
        games: 0,
        kept_from: None,
        checked_days_ago: None,
        is_kept_up_to_date: true,
        can_fetch_older: false,
        check_opens_in: 0,
        older_opens_in: 0,
    };
    assert_eq!((yours.report.games, yours.accounts), (0, vec![nothing]));
}

#[test]
fn the_report_follows_a_change_of_selection_at_once() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    let games = vec![
        fetched_game(Speed::Blitz, "2026-01-09T10:00:00Z"),
        fetched_game(Speed::Bullet, "2026-01-10T10:00:00Z"),
        fetched_game(Speed::Bullet, "2026-01-11T10:00:00Z"),
    ];
    check(&mut trainer, &zoe, games);
    assert_eq!(counted(&trainer), 1);
    let mut selection = trainer.selection().unwrap();
    selection.speeds = vec![Speed::Bullet];
    trainer.set_selection(&selection).unwrap();
    assert_eq!(counted(&trainer), 2);
    selection.accounts = vec![];
    trainer.set_selection(&selection).unwrap();
    assert_eq!(counted(&trainer), 0);
    assert_eq!(accounts(&trainer)[0].games, 3, "still kept");
}

#[test]
fn the_page_says_when_a_fetch_is_allowed_again() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    let waits = |trainer: &Trainer| {
        let zoe = &accounts(trainer)[0];
        (zoe.check_opens_in, zoe.older_opens_in)
    };
    check(&mut trainer, &zoe, vec![]);
    assert_eq!(waits(&trainer), (10, 0));
    setup.calendar.advance_minutes(3);
    let mut older = trainer
        .start_game_fetch(&zoe, FetchKind::Older)
        .unwrap()
        .unwrap();
    assert_eq!(waits(&trainer), (7, 1));
    setup.calendar.advance_minutes(7);
    assert_eq!(waits(&trainer), (0, 0));

    // The Account is as old as the games that are kept.
    assert!(accounts(&trainer)[0].can_fetch_older);
    assert_eq!(older.next(), Some(&Ask::Joined));
    let joined = Answer::Joined(Some("2025-02-01T00:00:00Z".parse().unwrap()));
    trainer.take_answer(&mut older, joined).unwrap();
    assert!(!accounts(&trainer)[0].can_fetch_older);
}

#[test]
fn games_survive_a_restart_and_a_reset_with_the_day_of_the_check() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    let game = |moves: &str, result, ended_at| FetchedGame {
        side: Side::White,
        moves: moves.into(),
        result,
        ..fetched_game(Speed::Blitz, ended_at)
    };
    let left = "e4 e5 Nf3 Nc6 Bc4 Bc5 b4";
    let games = vec![
        game(left, GameResult::Won, "2026-01-09T10:00:00Z"),
        game(
            "e4 e5 Nf3 Nc6 Bc4 Bc5",
            GameResult::Drawn,
            "2026-01-10T10:00:00Z",
        ),
    ];
    check(&mut trainer, &zoe, games);
    let before = trainer.your_games().unwrap().report;
    assert_eq!(before.openings.len(), 1);
    let italian = &before.openings[0];
    assert_eq!(italian.id.as_deref(), Some("italian-game"));
    assert_eq!((italian.games, italian.left_by_player), (2, 1));
    trainer.reset_progress().unwrap();
    drop(trainer);

    setup.calendar.advance(3);
    let yours = setup.open().your_games().unwrap();
    assert_eq!(yours.report, before);
    assert_eq!(yours.accounts[0].checked_days_ago, Some(3));
}

#[test]
fn games_disappear_with_their_account() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    let game = fetched_game(Speed::Blitz, "2026-01-09T10:00:00Z");
    check(&mut trainer, &zoe, vec![game]);
    assert_eq!(counted(&trainer), 1);
    trainer.remove_account(&zoe).unwrap();
    assert_eq!((counted(&trainer), accounts(&trainer)), (0, vec![]));

    trainer.add_account(&zoe).unwrap();
    assert_eq!(counted(&trainer), 0);
    assert_eq!(accounts(&trainer)[0].checked_days_ago, None);
}

#[test]
fn games_from_both_sites_are_added_up() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    for account in [lichess("zoe"), chess_com("zoe")] {
        trainer.add_account(&account).unwrap();
        let game = FetchedGame {
            opening: Some("Alekhine Defense: Normal Variation".into()),
            moves: "e4 Nf6 e5 Nd5".into(),
            ..fetched_game(Speed::Blitz, "2026-01-09T10:00:00Z")
        };
        check(&mut trainer, &account, vec![game]);
    }
    let report = trainer.your_games().unwrap().report;
    let openings: Vec<_> = report.openings.iter().map(|it| it.games).collect();
    assert_eq!((report.games, openings), (2, vec![2]));
}

/// What the clock said then is not known to be true.
#[test]
fn times_in_the_future_are_not_known() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    check(&mut trainer, &zoe, vec![]);
    setup.calendar.advance(-1);
    let zoe = accounts(&trainer).remove(0);
    assert_eq!(zoe.kept_from.as_deref(), Some("2025-01-30"));
    assert_eq!((zoe.checked_days_ago, zoe.check_opens_in), (None, 0));
    setup.calendar.advance(-1000);
    let zoe = accounts(&trainer).remove(0);
    assert_eq!((zoe.kept_from, zoe.can_fetch_older), (None, false));
}

/// The counts go away, and the games must be fetched.
#[test]
fn a_database_with_counted_games_is_upgraded() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), chess_com("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    trainer.set_sound_on(false).unwrap();
    drop(trainer);
    let connection = rusqlite::Connection::open(&setup.database).unwrap();
    back_to_0_6_0(&connection);
    connection
        .execute_batch(
            "UPDATE account SET counted_on = '2025-12-31', counted_with = 'a';
             UPDATE settings SET games_period = 'all';
             INSERT INTO game_count
             SELECT id, 'italian-game', 7, NULL, NULL, NULL, 3, 2, 1, '2025-12' FROM account;
             INSERT INTO game_count
             SELECT id, NULL, NULL, 'Alekhine Defense', 0, 'e4', 1, 0, 0, NULL FROM account;
             INSERT INTO game_departure
             SELECT id, 'italian-game', 'a', 'b4', 6, 1, 9, '2025-12' FROM account;",
        )
        .unwrap();

    let trainer = setup.open();
    assert_eq!(trainer.accounts().unwrap(), [zoe, adam]);
    assert!(!trainer.sound_on().unwrap());
    let yours = trainer.your_games().unwrap();
    assert_eq!(yours.report.games, 0);
    let unknown = |it: &KeptAccount| it.kept_from.is_none() && it.checked_days_ago.is_none();
    assert!(yours.accounts.iter().all(unknown));
    let left: u32 = connection
        .query_row(
            "SELECT count(*) FROM sqlite_schema WHERE name LIKE 'game_count'
             OR name LIKE 'game_departure' OR sql LIKE '%counted_%' OR sql LIKE '%games_period%'",
            (),
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(left, 0);
}

/// The database of version 0.2.0, the last one before Your Games.
#[test]
fn accounts_from_before_there_were_games_are_kept() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    trainer.set_sound_on(false).unwrap();
    drop(trainer);
    let connection = rusqlite::Connection::open(&setup.database).unwrap();
    back_to_0_6_0(&connection);
    connection
        .execute_batch(
            "DROP TABLE line_try;
             ALTER TABLE settings DROP COLUMN began_on;
             ALTER TABLE account DROP COLUMN counted_with;
             ALTER TABLE settings DROP COLUMN against_e4;
             ALTER TABLE settings DROP COLUMN engine_asked_at;
             ALTER TABLE settings DROP COLUMN engine_failures;
             DROP TABLE turning_point;
             DROP TABLE game_gone_through;
             DROP TABLE kept_month;
             DROP TABLE kept_game;
             ALTER TABLE account DROP COLUMN in_selection;
             ALTER TABLE account DROP COLUMN first_month;
             ALTER TABLE settings DROP COLUMN selection_speeds;
             ALTER TABLE settings DROP COLUMN selection_from;
             ALTER TABLE settings DROP COLUMN selection_to;
             ALTER TABLE settings DROP COLUMN engine_cores;
             ALTER TABLE settings DROP COLUMN pieces;
             ALTER TABLE settings DROP COLUMN board;
             ALTER TABLE settings DROP COLUMN dark_theme;
             ALTER TABLE settings DROP COLUMN light_theme;
             ALTER TABLE settings DROP COLUMN mode;
             DROP TABLE pack;
             ALTER TABLE settings DROP COLUMN pack_asked_at;
             ALTER TABLE settings DROP COLUMN pack_failures;
             DROP TABLE exercise_try;
             DROP TABLE game_departure;
             DROP TABLE snapshot_try;
             ALTER TABLE settings DROP COLUMN games_period;
             ALTER TABLE settings DROP COLUMN news_read;
             ALTER TABLE learned_line DROP COLUMN seen_on;
             DROP TABLE game_count;
             ALTER TABLE account DROP COLUMN counted_on;
             PRAGMA user_version = 9;",
        )
        .unwrap();

    let mut trainer = setup.open();
    assert_eq!(trainer.accounts().unwrap(), std::slice::from_ref(&zoe));
    assert!(!trainer.sound_on().unwrap());
    let game = fetched_game(Speed::Blitz, "2026-01-09T10:00:00Z");
    check(&mut trainer, &zoe, vec![game]);
    assert_eq!(counted(&trainer), 1);
}
