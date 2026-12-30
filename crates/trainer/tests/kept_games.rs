//! The player's games, kept on the computer.

mod common;

use common::{Calendar, back_to_0_6_0, fetched_game};
use trainer::{
    Account, Ending, FetchedGame, GameResult, Selection, Side, Site, Speed, TurningPoint,
};

fn chess_com(username: &str) -> Account {
    Account::new(Site::ChessCom, username).unwrap()
}

/// Every game of the Account.
fn everything(account: &Account) -> Selection {
    Selection {
        accounts: vec![account.clone()],
        speeds: Speed::ALL.to_vec(),
        from_month: None,
        to_month: None,
    }
}

#[test]
fn a_kept_game_is_read_back_with_all_its_parts() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    let adam = chess_com("adam");
    trainer.add_account(&adam).unwrap();
    let all = FetchedGame {
        address: "https://www.chess.com/game/live/2".into(),
        ended_at: "2026-01-09T10:00:00Z".parse().unwrap(),
        speed: Speed::Rapid,
        side: Side::White,
        result: GameResult::Lost,
        ending: Ending::Time,
        rating: Some(938),
        opponent_rating: Some(921),
        opening: Some("Italian Game".into()),
        moves: "e4 e5 Nf3".into(),
    };
    let few = FetchedGame {
        address: "https://www.chess.com/game/live/1".into(),
        ended_at: "2026-01-08T10:00:00Z".parse().unwrap(),
        ending: Ending::Other,
        rating: None,
        opponent_rating: None,
        opening: None,
        ..all.clone()
    };
    let games = [all, few];
    trainer.keep_month(&adam, "2026-01", &games).unwrap();
    drop(trainer);

    let trainer = calendar.open(&database);
    let kept = trainer.kept_to_go_through(&adam, &everything(&adam));
    assert_eq!(kept.unwrap(), games);
}

#[test]
fn a_game_can_end_in_every_way() {
    let mut trainer = common::trainer();
    let adam = chess_com("adam");
    trainer.add_account(&adam).unwrap();
    let endings = [
        Ending::Checkmate,
        Ending::Resignation,
        Ending::Time,
        Ending::Left,
        Ending::Other,
    ];
    let games = endings
        .iter()
        .enumerate()
        .map(|(day, &ending)| FetchedGame {
            ending,
            ..fetched_game(Speed::Blitz, &format!("2025-12-{:02}T10:00:00Z", 20 - day))
        });
    let games: Vec<_> = games.collect();
    trainer.keep_month(&adam, "2025-12", &games).unwrap();
    let kept = trainer.kept_to_go_through(&adam, &everything(&adam));
    assert_eq!(kept.unwrap(), games);
}

#[test]
fn two_games_that_ended_in_the_same_instant_are_both_kept() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Calendar::starting_in_january().open(&database);
    let adam = chess_com("adam");
    trainer.add_account(&adam).unwrap();
    let twice = [
        fetched_game(Speed::Blitz, "2026-01-09T10:00:00Z"),
        fetched_game(Speed::Rapid, "2026-01-09T10:00:00Z"),
    ];
    trainer.keep_month(&adam, "2026-01", &twice).unwrap();
    let kept: u32 = rusqlite::Connection::open(&database)
        .unwrap()
        .query_row("SELECT count(*) FROM kept_game", (), |row| row.get(0))
        .unwrap();
    assert_eq!(kept, 2);

    // Only the end tells a game that is gone through from another.
    let in_run = trainer.kept_to_go_through(&adam, &everything(&adam));
    assert_eq!(in_run.unwrap(), twice[..1]);
    for game in &twice {
        trainer
            .save_gone_through(&adam, game.ended_at, game.speed, &[])
            .unwrap();
    }
    assert_eq!(trainer.turning_points().unwrap().games, 1);
}

#[test]
fn an_upgrade_keeps_what_is_gone_through_and_forgets_the_months() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    let adam = chess_com("adam");
    trainer.add_account(&adam).unwrap();
    let ended_at = "2025-11-09T10:00:00Z".parse().unwrap();
    let point = TurningPoint {
        move_number: 3,
        start: "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 2 3".into(),
        opponent_move: Some("d1h5".into()),
        played: "g8f6".into(),
        best_line: vec!["g7g6".into()],
        answer_line: vec!["h5f7".into()],
        chance_before: 47,
        chance_after: 0,
        score_before: None,
        score_after: None,
        missed: false,
        gain: None,
        exercise: None,
    };
    trainer
        .save_gone_through(&adam, ended_at, Speed::Blitz, &[point])
        .unwrap();
    trainer
        .set_level(trainer::Level::Improving)
        .expect("one who is shown every Turning Point");
    drop(trainer);
    let connection = rusqlite::Connection::open(&database).unwrap();
    back_to_0_6_0(&connection);
    connection
        .execute_batch(
            "INSERT INTO kept_month SELECT id, '2025-11' FROM account;
             INSERT INTO kept_game
             SELECT id, '2025-11', 0, 'blitz', 1, 'won', 'e4' FROM account;",
        )
        .unwrap();
    drop(connection);

    let trainer = calendar.open(&database);
    let screen = trainer.turning_points().unwrap();
    assert_eq!((screen.games, screen.turning_points.len()), (1, 1));
    let chosen = everything(&adam);
    let listed = ["2025-11".to_owned()];
    let next = trainer.next_month(&adam, &chosen, &listed, &[]).unwrap();
    assert_eq!(next.as_deref(), Some("2025-11"));
    assert_eq!(trainer.kept_to_go_through(&adam, &chosen).unwrap(), []);
}
