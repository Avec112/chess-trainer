//! Counts of the player's games, kept between visits.

mod common;

use common::{Calendar, back_to_0_6_0, environment, opening, trainer};
use jiff::civil::{Date, date};
use trainer::{Account, Content, CountedAccount, Game, GameResult, Period, Side, Site, Trainer};

fn lichess(username: &str) -> Account {
    Account::new(Site::Lichess, username).unwrap()
}

fn game<'a>(side: Side, moves: &'a str, opening: Option<&'a str>, result: GameResult) -> Game<'a> {
    Game {
        side,
        moves,
        opening,
        result,
        played_on: None,
    }
}

/// One game of every kind that is stored in its own way.
fn games() -> Vec<Game<'static>> {
    let alekhine = Some("Alekhine Defense: Normal Variation");
    vec![
        game(
            Side::White,
            "e4 e5 Nf3 Nc6 Bc4 Bc5 b4",
            None,
            GameResult::Won,
        ),
        game(
            Side::White,
            "e4 e5 Nf3 Nc6 Bc4 Bc5",
            None,
            GameResult::Drawn,
        ),
        game(Side::White, "e4 e5 Nf3 Nc6 Bc4 Bc5", None, GameResult::Won),
        game(Side::Black, "e4 Nf6 e5 Nd5", alekhine, GameResult::Lost),
        game(Side::Black, "a3 a6", None, GameResult::Drawn),
    ]
}

fn save(trainer: &mut Trainer, account: &Account, games: &[Game]) {
    let counts = trainer.count_games(games.iter().copied());
    trainer.save_game_counts(account, &counts).unwrap();
}

fn counted(account: &Account, games: u32, days_ago: i32) -> CountedAccount {
    CountedAccount {
        account: account.clone(),
        games,
        counted_days_ago: Some(days_ago),
        is_outdated: false,
    }
}

#[test]
fn counts_survive_a_restart_with_their_date() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let account = lichess("zoe");
    let mut trainer = calendar.open(&database);
    trainer.set_games_period(Period::All).unwrap();
    trainer.add_account(&account).unwrap();
    save(&mut trainer, &account, &games());
    let expected = trainer.game_report(&trainer.count_games(games())).unwrap();
    assert_eq!(expected.games, 5);
    assert_eq!(expected.openings[0].left_by_player, 1);
    trainer.reset_progress().unwrap();
    drop(trainer);

    calendar.advance(3);
    let yours = calendar.open(&database).your_games().unwrap();
    assert_eq!(yours.report, expected, "also kept by the reset");
    assert_eq!(yours.accounts, [counted(&account, 5, 3)]);
}

#[test]
fn new_counts_replace_those_of_the_same_account() {
    let mut trainer = trainer();
    trainer.set_games_period(Period::All).unwrap();
    let (first, second) = (lichess("zoe"), lichess("adam"));
    for account in [&first, &second] {
        trainer.add_account(account).unwrap();
        save(&mut trainer, account, &games());
    }
    save(&mut trainer, &lichess("ZOE"), &games()[..2]);
    let yours = trainer.your_games().unwrap();
    assert_eq!(
        yours.accounts,
        [counted(&first, 2, 0), counted(&second, 5, 0)]
    );
    assert_eq!(yours.report.games, 7);
}

#[test]
fn counts_disappear_with_their_account() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let account = lichess("zoe");
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    trainer.add_account(&account).unwrap();
    save(&mut trainer, &account, &games());
    trainer.remove_account(&account).unwrap();
    let rows: u32 = rusqlite::Connection::open(&database)
        .unwrap()
        .query_row("SELECT count(*) FROM game_count", (), |row| row.get(0))
        .unwrap();
    assert_eq!(rows, 0);

    trainer.add_account(&account).unwrap();
    let yours = trainer.your_games().unwrap();
    assert_eq!(yours.report.games, 0);
    assert_eq!(yours.accounts[0].counted_days_ago, None, "not counted");
}

#[test]
fn counts_are_not_saved_for_an_account_that_was_removed_meanwhile() {
    let mut trainer = trainer();
    let account = lichess("zoe");
    save(&mut trainer, &account, &games());
    trainer.add_account(&account).unwrap();
    assert_eq!(trainer.your_games().unwrap().report.games, 0);
}

#[test]
fn games_from_both_sites_are_added_up() {
    let mut trainer = trainer();
    trainer.set_games_period(Period::All).unwrap();
    let accounts = [Site::Lichess, Site::ChessCom].map(|site| Account::new(site, "zoe").unwrap());
    for account in &accounts {
        trainer.add_account(account).unwrap();
        save(&mut trainer, account, &games());
    }
    let yours = trainer.your_games().unwrap();
    assert_eq!(
        yours.accounts,
        accounts.map(|account| counted(&account, 5, 0))
    );
    assert_eq!(yours.report.games, 10);
}

#[test]
fn counts_made_with_other_openings_are_outdated_until_a_new_lookup() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let (first, second) = (lichess("zoe"), lichess("adam"));
    let open = |lines: &[(&str, &str)]| {
        let file = opening("white", lines);
        let content = Content {
            openings: &[&file],
            ..Content::default()
        };
        Trainer::with_content(environment(&database), content).unwrap()
    };
    let outdated = |trainer: &Trainer| {
        let accounts = trainer.your_games().unwrap().accounts;
        accounts.iter().map(|it| it.is_outdated).collect::<Vec<_>>()
    };
    let mut trainer = open(&[("a", "e4 e5 Nf3")]);
    trainer.add_account(&first).unwrap();
    trainer.add_account(&second).unwrap();
    assert_eq!(outdated(&trainer), [false, false], "not counted yet");
    save(&mut trainer, &first, &games());
    save(&mut trainer, &second, &games());
    drop(trainer);

    assert_eq!(outdated(&open(&[("a", "e4 e5 Nf3")])), [false, false]);
    let mut trainer = open(&[("a", "e4 e5 Nf3"), ("b", "e4 c5 Nf3")]);
    assert_eq!(outdated(&trainer), [true, true]);
    save(&mut trainer, &first, &games());
    assert_eq!(outdated(&trainer), [false, true]);
}

/// The database of version 0.2.0, the last one without counts.
#[test]
fn accounts_from_before_there_were_counts_are_kept() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let account = lichess("zoe");
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    trainer.add_account(&account).unwrap();
    trainer.set_sound_on(false).unwrap();
    drop(trainer);
    let connection = rusqlite::Connection::open(&database).unwrap();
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

    let mut trainer = Trainer::open(environment(&database)).unwrap();
    assert_eq!(trainer.accounts().unwrap(), std::slice::from_ref(&account));
    trainer.set_games_period(Period::All).unwrap();
    assert!(!trainer.sound_on().unwrap());
    save(&mut trainer, &account, &games());
    assert_eq!(trainer.your_games().unwrap().report.games, 5);
}

/// A game of the month, against an opening the app lacks.
fn games_on(times: usize, played_on: Option<Date>) -> Vec<Game<'static>> {
    let game = Game {
        played_on,
        ..game(Side::Black, "a3 a6", None, GameResult::Won)
    };
    vec![game; times]
}

fn shown(trainer: &Trainer) -> (u32, Period, u32) {
    let yours = trainer.your_games().unwrap();
    (
        yours.report.games,
        yours.used_period,
        yours.games_without_month,
    )
}

/// Today is 2026-01-30.
#[test]
fn a_period_has_the_whole_months_back_to_the_one_it_starts_in() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Calendar::starting_in_january().open(&database);
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    let games = [
        games_on(20, Some(date(2025, 10, 1))),
        games_on(1, Some(date(2025, 9, 30))),
        games_on(2, Some(date(2025, 1, 1))),
        games_on(4, Some(date(2024, 12, 31))),
        games_on(8, None),
    ]
    .concat();
    save(&mut trainer, &account, &games);

    assert_eq!(trainer.games_period().unwrap(), Period::LastThreeMonths);
    assert_eq!(shown(&trainer), (20, Period::LastThreeMonths, 8));
    for (period, games) in [(Period::LastTwelveMonths, 23), (Period::All, 35)] {
        trainer.set_games_period(period).unwrap();
        assert_eq!(shown(&trainer), (games, period, 8));
        let yours = trainer.your_games().unwrap();
        assert_eq!(yours.accounts, [counted(&account, 35, 0)]);
    }
}

#[test]
fn too_few_games_in_3_months_of_all_accounts_give_12_months() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Calendar::starting_in_january().open(&database);
    let (first, second) = (lichess("zoe"), lichess("adam"));
    let old = games_on(5, Some(date(2025, 5, 1)));
    for account in [&first, &second] {
        trainer.add_account(account).unwrap();
    }
    save(
        &mut trainer,
        &first,
        &[games_on(10, Some(date(2026, 1, 1))), old].concat(),
    );
    save(&mut trainer, &second, &games_on(9, Some(date(2026, 1, 1))));
    assert_eq!(shown(&trainer), (24, Period::LastTwelveMonths, 0));
    assert_eq!(trainer.games_period().unwrap(), Period::LastThreeMonths);

    save(&mut trainer, &second, &games_on(10, Some(date(2026, 1, 1))));
    assert_eq!(shown(&trainer), (20, Period::LastThreeMonths, 0));
}

#[test]
fn a_player_who_returns_after_years_gets_all_their_games() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Calendar::starting_in_january().open(&database);
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    let old = games_on(200, Some(date(2020, 5, 1)));
    let games = |new| [games_on(new, Some(date(2026, 1, 1))), old.clone()].concat();

    save(&mut trainer, &account, &games(19));
    assert!(trainer.your_games().unwrap().report.has_advice);
    for period in [Period::LastThreeMonths, Period::LastTwelveMonths] {
        trainer.set_games_period(period).unwrap();
        assert_eq!(shown(&trainer), (219, Period::All, 0));
        save(&mut trainer, &account, &games(20));
        assert_eq!(shown(&trainer), (20, period, 0));
        save(&mut trainer, &account, &games(19));
    }
}

#[test]
fn the_period_is_remembered_and_only_months_are_stored() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let account = lichess("zoe");
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    trainer.add_account(&account).unwrap();
    save(
        &mut trainer,
        &account,
        &games_on(2, Some(date(2025, 12, 31))),
    );
    trainer.set_games_period(Period::All).unwrap();
    trainer.reset_progress().unwrap();
    drop(trainer);

    let trainer = Trainer::open(environment(&database)).unwrap();
    assert_eq!(trainer.games_period().unwrap(), Period::All);
    let month: String = rusqlite::Connection::open(&database)
        .unwrap()
        .query_row("SELECT month FROM game_count", (), |row| row.get(0))
        .unwrap();
    assert_eq!(month, "2025-12");
}

#[test]
fn counts_from_before_there_were_months_are_kept_under_all() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let account = lichess("zoe");
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    trainer.add_account(&account).unwrap();
    save(&mut trainer, &account, &games());
    drop(trainer);
    let connection = rusqlite::Connection::open(&database).unwrap();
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
             ALTER TABLE settings DROP COLUMN games_period;
             ALTER TABLE settings DROP COLUMN news_read;
             ALTER TABLE game_count DROP COLUMN month;
             ALTER TABLE game_departure DROP COLUMN month;
             PRAGMA user_version = 13;",
        )
        .unwrap();

    let mut trainer = Trainer::open(environment(&database)).unwrap();
    assert_eq!(shown(&trainer), (5, Period::All, 5));
    assert!(trainer.your_games().unwrap().accounts[0].is_outdated);
    let mut recent = games_on(20, Some(date(2026, 1, 1)));
    recent.extend(games());
    save(&mut trainer, &account, &recent);
    assert_eq!(shown(&trainer), (20, Period::LastThreeMonths, 5));
}
