//! Counts of the player's games, kept between visits.

mod common;

use common::{Calendar, environment, trainer};
use trainer::{Account, CountedAccount, Game, GameResult, Side, Site, Trainer};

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
    }
}

#[test]
fn counts_survive_a_restart_with_their_date() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let account = lichess("zoe");
    let mut trainer = calendar.open(&database);
    trainer.add_account(&account).unwrap();
    save(&mut trainer, &account, &games());
    let expected = trainer.game_report(&trainer.count_games(games())).unwrap();
    assert_eq!(expected.games, 5);
    assert_eq!(expected.openings[0].left_by_player, 1);
    trainer.reset_progress().unwrap();
    drop(trainer);

    calendar.advance(3);
    let yours = calendar.open(&database).your_openings().unwrap();
    assert_eq!(yours.report, expected, "also kept by the reset");
    assert_eq!(yours.accounts, [counted(&account, 5, 3)]);
}

#[test]
fn new_counts_replace_those_of_the_same_account() {
    let mut trainer = trainer();
    let (first, second) = (lichess("zoe"), lichess("adam"));
    for account in [&first, &second] {
        trainer.add_account(account).unwrap();
        save(&mut trainer, account, &games());
    }
    save(&mut trainer, &lichess("ZOE"), &games()[..2]);
    let yours = trainer.your_openings().unwrap();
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
    let yours = trainer.your_openings().unwrap();
    assert_eq!(yours.report.games, 0);
    assert_eq!(yours.accounts[0].counted_days_ago, None, "not counted");
}

#[test]
fn counts_are_not_saved_for_an_account_that_was_removed_meanwhile() {
    let mut trainer = trainer();
    let account = lichess("zoe");
    save(&mut trainer, &account, &games());
    trainer.add_account(&account).unwrap();
    assert_eq!(trainer.your_openings().unwrap().report.games, 0);
}

#[test]
fn games_from_both_sites_are_added_up() {
    let mut trainer = trainer();
    let accounts = [Site::Lichess, Site::ChessCom].map(|site| Account::new(site, "zoe").unwrap());
    for account in &accounts {
        trainer.add_account(account).unwrap();
        save(&mut trainer, account, &games());
    }
    let yours = trainer.your_openings().unwrap();
    assert_eq!(
        yours.accounts,
        accounts.map(|account| counted(&account, 5, 0))
    );
    assert_eq!(yours.report.games, 10);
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
    rusqlite::Connection::open(&database)
        .unwrap()
        .execute_batch(
            "DROP TABLE game_departure;
             DROP TABLE snapshot_try;
             ALTER TABLE learned_line DROP COLUMN seen_on;
             DROP TABLE game_count;
             ALTER TABLE account DROP COLUMN counted_on;
             PRAGMA user_version = 9;",
        )
        .unwrap();

    let mut trainer = Trainer::open(environment(&database)).unwrap();
    assert_eq!(trainer.accounts().unwrap(), std::slice::from_ref(&account));
    assert!(!trainer.sound_on().unwrap());
    save(&mut trainer, &account, &games());
    assert_eq!(trainer.your_openings().unwrap().report.games, 5);
}
