mod common;

use std::path::Path;

use common::{Calendar, back_to_0_6_0, environment, learn, trainer};
use trainer::{
    Amount, Help, Level, Look, OpponentHelp, PlayOnHelp, Strength, Trainer, TrainerError,
};

const PHILIDOR: &str = "italian-philidor";
const CARO: &str = "caro-kann-advance";

#[test]
fn reset_removes_all_training_progress() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    let new_player = (trainer.start_screen().unwrap(), trainer.openings().unwrap());
    learn(&mut trainer, PHILIDOR);
    learn(&mut trainer, CARO);
    trainer.start_practice(PHILIDOR).unwrap();
    trainer.play_move("a2", "a3").unwrap();
    calendar.advance(1);
    assert_eq!(trainer.due_lines().unwrap().len(), 2);

    trainer.reset_progress().unwrap();

    assert!(trainer.learned_lines().unwrap().is_empty());
    assert!(trainer.due_lines().unwrap().is_empty());
    assert_eq!(trainer.wrong_moves(PHILIDOR).unwrap(), 0);
    let after = (trainer.start_screen().unwrap(), trainer.openings().unwrap());
    assert_eq!(after, new_player);
}

#[test]
fn reset_ends_the_session_in_progress() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    learn(&mut trainer, PHILIDOR);
    learn(&mut trainer, CARO);
    calendar.advance(1);
    trainer.start_due_practice().unwrap();

    trainer.reset_progress().unwrap();

    assert!(matches!(
        trainer.play_opponent_move().err(),
        Some(TrainerError::NoSession)
    ));
    assert_eq!(trainer.next_due_line().unwrap(), None);
}

#[test]
fn sound_is_on_until_the_player_turns_it_off() {
    let mut trainer = trainer();
    assert!(trainer.sound_on().unwrap());
    trainer.set_sound_on(false).unwrap();
    assert!(!trainer.sound_on().unwrap());
    trainer.set_sound_on(true).unwrap();
    assert!(trainer.sound_on().unwrap());
}

#[test]
fn update_checks_are_on_until_the_player_turns_them_off() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    let mut first = open();
    assert!(first.update_checks_on().unwrap());
    first.set_update_checks_on(false).unwrap();
    drop(first);

    let mut second = open();
    assert!(!second.update_checks_on().unwrap(), "remembered");
    second.reset_progress().unwrap();
    assert!(!second.update_checks_on().unwrap(), "kept by the reset");
    assert!(second.sound_on().unwrap(), "separate from the sound");
    second.set_update_checks_on(true).unwrap();
    assert!(second.update_checks_on().unwrap());
}

#[test]
fn the_cores_of_the_engine_are_not_chosen_until_the_player_does() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    let mut first = open();
    assert_eq!(first.engine_cores().unwrap(), None);
    first.set_engine_cores(2).unwrap();
    drop(first);

    let second = open();
    assert_eq!(second.engine_cores().unwrap(), Some(2), "remembered");
}

#[test]
fn the_help_when_playing_on_is_remembered_for_each_place() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    let mut first = open();
    let help = first.play_on_help().unwrap();
    let at_first = PlayOnHelp {
        complete: Help {
            opponent: OpponentHelp::Play,
            strength: Strength::Level,
            shows_own: false,
        },
        turning_points: Help {
            opponent: OpponentHelp::Show,
            strength: Strength::Best,
            shows_own: false,
        },
    };
    assert_eq!(help, at_first);

    let chosen = PlayOnHelp {
        turning_points: Help {
            opponent: OpponentHelp::Player,
            strength: Strength::Level,
            shows_own: true,
        },
        ..at_first
    };
    first.set_play_on_help(&chosen).unwrap();
    first.reset_progress().unwrap();
    drop(first);
    assert_eq!(open().play_on_help().unwrap(), chosen);
}

#[test]
fn the_news_stay_read_until_there_is_a_newer_version() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    let mut first = open();
    assert_eq!(first.news_read().unwrap(), "");
    first.set_news_read("0.3.0").unwrap();
    first.reset_progress().unwrap();
    drop(first);
    assert_eq!(open().news_read().unwrap(), "0.3.0");
}

#[test]
fn the_region_is_not_chosen_until_the_player_does_it() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    drop(open());
    back_to_0_6_0(&rusqlite::Connection::open(&database).unwrap());

    let mut first = open();
    assert_eq!(first.chosen_region().unwrap(), "");
    first.set_chosen_region("NO").unwrap();
    drop(first);

    let mut second = open();
    assert_eq!(second.chosen_region().unwrap(), "NO", "remembered");
    second.reset_progress().unwrap();
    assert_eq!(second.chosen_region().unwrap(), "NO", "kept by the reset");
    second.set_chosen_region("").unwrap();
    assert_eq!(second.chosen_region().unwrap(), "");
}

#[test]
fn a_reset_and_the_sound_setting_survive_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    let mut first = open();
    first.set_sound_on(false).unwrap();
    learn(&mut first, PHILIDOR);
    drop(first);

    let mut second = open();
    assert!(!second.sound_on().unwrap(), "remembered");
    second.reset_progress().unwrap();
    assert!(!second.sound_on().unwrap(), "kept by the reset");
    drop(second);

    let third = open();
    assert!(!third.sound_on().unwrap());
    assert!(third.learned_lines().unwrap().is_empty());
}

#[test]
fn the_level_is_beginner_until_the_player_changes_it() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    let mut first = open();
    assert_eq!(first.level().unwrap(), Level::Beginner);
    first.set_level(Level::Improving).unwrap();
    first.reset_progress().unwrap();
    assert_eq!(
        first.level().unwrap(),
        Level::Improving,
        "kept by the reset"
    );
    drop(first);

    let mut second = open();
    assert_eq!(second.level().unwrap(), Level::Improving, "remembered");
    second.set_level(Level::Experienced).unwrap();
    assert_eq!(second.level().unwrap(), Level::Experienced);
}

/// The database of version 0.1.2, the last one without a Level.
const DATABASE_0_1_2: &str = "
    CREATE TABLE learned_line (
        line_id TEXT PRIMARY KEY,
        learned_on TEXT NOT NULL
    ) STRICT;
    ALTER TABLE learned_line ADD COLUMN wrong_moves INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE learned_line ADD COLUMN interval_days INTEGER NOT NULL DEFAULT 1;
    ALTER TABLE learned_line ADD COLUMN due_on TEXT NOT NULL DEFAULT '';
    UPDATE learned_line SET due_on = date(learned_on, '+1 day');
    CREATE TABLE settings (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        sound_on INTEGER NOT NULL DEFAULT 1
    ) STRICT;
    INSERT INTO settings DEFAULT VALUES;
    ALTER TABLE settings ADD COLUMN update_checks_on INTEGER NOT NULL DEFAULT 1;
    PRAGMA user_version = 5;
    INSERT INTO learned_line (line_id, learned_on, due_on)
        VALUES ('italian-philidor', '2026-01-01', '2026-01-02');
    UPDATE settings SET sound_on = 0;
";

#[test]
fn progress_from_before_levels_is_kept() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let old = rusqlite::Connection::open(&database).unwrap();
    old.execute_batch(DATABASE_0_1_2).unwrap();
    drop(old);

    let trainer = Trainer::open(environment(&database)).unwrap();
    assert_eq!(trainer.learned_lines().unwrap(), [PHILIDOR]);
    assert_eq!(trainer.start_screen().unwrap().next_due_in_days, Some(1));
    assert!(!trainer.sound_on().unwrap());
    assert_eq!(trainer.level().unwrap(), Level::Beginner);
    assert_eq!(trainer.engine_cores().unwrap(), None);
}

#[test]
fn a_level_this_version_does_not_know_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let trainer = Trainer::open(environment(&database)).unwrap();
    let other = rusqlite::Connection::open(&database).unwrap();
    other
        .execute("UPDATE settings SET level = 'master'", ())
        .unwrap();
    assert!(matches!(trainer.level(), Err(TrainerError::Database(_))));
}

#[test]
fn the_amount_follows_the_level_until_the_player_changes_it() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    let mut first = open();
    assert_eq!(first.amount().unwrap(), Amount::FollowLevel);
    drop(first);

    for amount in [
        Amount::ALittle,
        Amount::More,
        Amount::Everything,
        Amount::FollowLevel,
    ] {
        first = open();
        first.set_amount(amount).unwrap();
        first.reset_progress().unwrap();
        assert_eq!(first.amount().unwrap(), amount, "kept by the reset");
        drop(first);
        assert_eq!(open().amount().unwrap(), amount, "remembered");
    }
}

#[test]
fn an_amount_this_version_does_not_know_is_an_error() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let trainer = Trainer::open(environment(&database)).unwrap();
    let other = rusqlite::Connection::open(&database).unwrap();
    other
        .execute("UPDATE settings SET amount = 'endless'", ())
        .unwrap();
    assert!(matches!(trainer.amount(), Err(TrainerError::Database(_))));
}

#[test]
fn the_look_is_not_chosen_until_the_player_does_it() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = || Trainer::open(environment(&database)).unwrap();
    let mut first = open();
    assert_eq!(first.look().unwrap(), Look::default());
    let chosen = Look {
        pieces: "arv".into(),
        board: "brown".into(),
        dark_theme: "forest".into(),
        light_theme: "slate".into(),
        mode: "system".into(),
    };
    first.set_look(&chosen).unwrap();
    first.reset_progress().unwrap();
    assert_eq!(first.look().unwrap(), chosen, "kept by the reset");
    drop(first);
    assert_eq!(open().look().unwrap(), chosen, "remembered");
}

#[test]
fn a_theme_from_before_dark_and_light_had_their_own_is_kept_for_both() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    drop(Trainer::open(environment(&database)).unwrap());
    let connection = rusqlite::Connection::open(&database).unwrap();
    back_to_0_6_0(&connection);
    connection
        .execute_batch(
            "DROP TABLE line_try;
             ALTER TABLE settings DROP COLUMN began_on;
             ALTER TABLE account DROP COLUMN counted_with;
             ALTER TABLE settings DROP COLUMN against_e4;
             ALTER TABLE settings DROP COLUMN light_theme;
             ALTER TABLE settings RENAME COLUMN dark_theme TO theme;
             UPDATE settings SET theme = 'forest';
             PRAGMA user_version = 24;",
        )
        .unwrap();

    let look = Trainer::open(environment(&database))
        .unwrap()
        .look()
        .unwrap();
    assert_eq!(
        (look.dark_theme.as_str(), look.light_theme.as_str()),
        ("forest", "forest")
    );
}
