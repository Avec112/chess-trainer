mod common;

use common::environment;
use trainer::{Account, Level, Rating, Site, Speed, Suggestion, Trainer, TrainerError};

fn rating(speed: Speed, value: u32) -> Rating {
    Rating {
        speed,
        value,
        deviation: Some(60),
        games: 200,
    }
}

fn account(site: Site, username: &str) -> Account {
    Account::new(site, username).unwrap()
}

#[test]
fn the_level_follows_the_limits_of_each_site_and_speed() {
    let limits = [
        (Site::Lichess, Speed::Blitz, 1100, 1500),
        (Site::Lichess, Speed::Rapid, 1100, 1500),
        (Site::ChessCom, Speed::Blitz, 500, 1100),
        (Site::ChessCom, Speed::Rapid, 800, 1350),
    ];
    for (site, speed, improving, experienced) in limits {
        let level = |value| rating(speed, value).level(site);
        assert_eq!(level(improving - 1), Level::Beginner);
        assert_eq!(level(improving), Level::Improving);
        assert_eq!(level(experienced - 1), Level::Improving);
        assert_eq!(level(experienced), Level::Experienced);
    }
}

/// The player sees the same limits in a table.
#[test]
fn the_table_in_the_ui_has_the_same_limits() {
    let texts = include_str!("../../../src/lib/text.ts");
    let columns = [
        (Site::Lichess, Speed::Blitz),
        (Site::ChessCom, Speed::Blitz),
        (Site::ChessCom, Speed::Rapid),
    ];
    let lowest = |level| {
        columns.map(|(site, speed)| {
            (0..4000)
                .find(|&value| rating(speed, value).level(site) == level)
                .unwrap()
        })
    };
    let improving = lowest(Level::Improving);
    let experienced = lowest(Level::Experienced);
    let cells = |cell: &dyn Fn(usize) -> String| {
        (0..columns.len())
            .map(|column| format!("\"{}\"", cell(column)))
            .collect::<Vec<_>>()
            .join(", ")
    };
    for row in [
        format!(
            "[\"Beginner\", {},",
            cells(&|column| format!("Below {}", improving[column]))
        ),
        format!(
            "[\"Improving\", {},",
            cells(&|column| format!("{} to {}", improving[column], experienced[column] - 1))
        ),
        format!(
            "[\"Experienced\", {},",
            cells(&|column| format!("{} and up", experienced[column]))
        ),
    ] {
        assert!(texts.contains(&row), "{row}");
    }
}

#[test]
fn the_speed_with_the_most_games_counts() {
    let blitz = Rating {
        games: 12,
        ..rating(Speed::Blitz, 900)
    };
    let rapid = Rating {
        games: 300,
        ..rating(Speed::Rapid, 1200)
    };
    assert_eq!(Rating::most_played([blitz, rapid]), Some(rapid));
    assert_eq!(Rating::most_played([rapid, blitz]), Some(rapid));
}

#[test]
fn a_speed_without_games_has_no_rating() {
    let unplayed = Rating {
        games: 0,
        ..rating(Speed::Blitz, 1500)
    };
    assert_eq!(Rating::most_played([unplayed]), None);
}

#[test]
fn a_rating_is_uncertain_when_its_deviation_is_above_110() {
    let with_deviation = |deviation| Rating {
        deviation,
        ..rating(Speed::Blitz, 1200)
    };
    assert!(!with_deviation(Some(110)).is_uncertain());
    assert!(with_deviation(Some(111)).is_uncertain());
    assert!(with_deviation(None).is_uncertain(), "not known");
}

#[test]
fn the_highest_certain_level_is_suggested() {
    let uncertain = Rating {
        deviation: Some(200),
        ..rating(Speed::Blitz, 1900)
    };
    let suggestion = Suggestion::from_ratings([
        (Site::Lichess, rating(Speed::Blitz, 900)),
        (Site::ChessCom, rating(Speed::Rapid, 1000)),
        (Site::Lichess, uncertain),
    ]);
    assert_eq!(
        suggestion,
        Some(Suggestion {
            level: Level::Improving,
            is_uncertain: false
        })
    );
}

#[test]
fn uncertain_ratings_are_used_when_there_are_no_others() {
    let uncertain = Rating {
        deviation: Some(200),
        ..rating(Speed::Blitz, 1200)
    };
    assert_eq!(
        Suggestion::from_ratings([(Site::Lichess, uncertain)]),
        Some(Suggestion {
            level: Level::Improving,
            is_uncertain: true
        })
    );
    assert_eq!(Suggestion::from_ratings([]), None);
}

#[test]
fn a_username_can_only_have_the_characters_the_sites_allow() {
    assert_eq!(
        account(Site::Lichess, "  Some_Name-1 ").username(),
        "Some_Name-1"
    );
    for username in [
        "",
        " ",
        "a",
        "a/b",
        "a?b",
        "a b",
        "..",
        "a%2e",
        "bjørn",
        &"a".repeat(31),
    ] {
        assert!(
            Account::new(Site::Lichess, username).is_none(),
            "{username}"
        );
    }
}

#[test]
fn accounts_are_kept_in_the_order_they_were_added() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    let first = account(Site::Lichess, "Zoe");
    let second = account(Site::Lichess, "adam");
    let third = account(Site::ChessCom, "zoe");
    let mut trainer = open();
    assert!(trainer.accounts().unwrap().is_empty());
    for added in [&first, &second, &third] {
        trainer.add_account(added).unwrap();
    }
    trainer.add_account(&account(Site::Lichess, "ZOE")).unwrap();
    trainer.reset_progress().unwrap();
    drop(trainer);

    let mut trainer = open();
    assert_eq!(
        trainer.accounts().unwrap(),
        [first.clone(), second.clone(), third.clone()],
        "remembered once each, and kept by the reset"
    );
    trainer
        .remove_account(&account(Site::Lichess, "zoe"))
        .unwrap();
    assert_eq!(trainer.accounts().unwrap(), [second, third]);
}

#[test]
fn an_account_this_version_does_not_know_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let trainer = Trainer::open(environment(&database)).unwrap();
    let other = rusqlite::Connection::open(&database).unwrap();
    other
        .execute(
            "INSERT INTO account (site, username) VALUES ('other', 'zoe')",
            (),
        )
        .unwrap();
    assert!(matches!(trainer.accounts(), Err(TrainerError::Database(_))));
}
