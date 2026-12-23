mod common;

use std::path::Path;

use common::{Calendar, environment, learn, trainer};
use trainer::{Trainer, TrainerError};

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
