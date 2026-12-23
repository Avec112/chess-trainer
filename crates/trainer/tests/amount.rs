mod common;

use std::path::Path;

use common::{Calendar, environment, learn, play_from_memory, trainer};
use trainer::{Amount, Level, Mode, SessionView, Trainer, Turn};

const GIUOCO: &str = "italian-giuoco-pianissimo";
const FRIED_LIVER: &str = "italian-fried-liver";
const POLERIO: &str = "italian-polerio";
const PHILIDOR: &str = "italian-philidor";
const SCANDINAVIAN: &str = "scandinavian-main-line";

fn trainer_at(amount: Amount) -> Trainer {
    let mut trainer = trainer();
    trainer.set_amount(amount).unwrap();
    trainer
}

/// Practises a Learned Line and returns the last view.
fn practise(trainer: &mut Trainer, line: &str) -> SessionView {
    let started = trainer.start_practice(line).unwrap();
    assert_eq!(started.mode, Mode::Practice);
    play_from_memory(trainer, started).pop().unwrap()
}

/// How many Lines the Italian Game has, and how many of them are learned.
fn italian_count(trainer: &Trainer) -> (usize, usize) {
    let openings = trainer.openings().unwrap();
    let italian = openings.iter().find(|o| o.id == "italian-game").unwrap();
    (italian.lines, italian.learned_lines)
}

#[test]
fn the_level_decides_where_lines_end() {
    for (level, white, black) in [
        (Level::Beginner, 7, 8),
        (Level::Improving, 9, 10),
        (Level::Experienced, 11, 12),
    ] {
        let mut trainer = trainer();
        trainer.set_level(level).unwrap();
        assert_eq!(learn(&mut trainer, GIUOCO).step, white, "{level:?}");
        assert_eq!(learn(&mut trainer, SCANDINAVIAN).step, black, "{level:?}");
    }
}

#[test]
fn the_amount_overrides_the_level() {
    for (level, amount, white, black) in [
        (Level::Experienced, Amount::ALittle, 7, 8),
        (Level::Beginner, Amount::More, 9, 10),
        (Level::Beginner, Amount::Everything, 11, 12),
    ] {
        let mut trainer = trainer_at(amount);
        trainer.set_level(level).unwrap();
        assert_eq!(learn(&mut trainer, GIUOCO).step, white, "{amount:?}");
        assert_eq!(learn(&mut trainer, SCANDINAVIAN).step, black, "{amount:?}");
    }
}

#[test]
fn a_line_shorter_than_the_limit_is_whole() {
    let mut trainer = trainer_at(Amount::More);
    assert_eq!(learn(&mut trainer, "scandinavian-nf3").step, 8);
}

#[test]
fn lines_outside_the_course_are_cut_too() {
    let mut trainer = trainer();
    assert_eq!(learn(&mut trainer, "ruy-lopez-morphy").step, 7);
}

#[test]
fn practice_goes_as_far_as_the_line_is_learned() {
    let mut trainer = trainer_at(Amount::ALittle);
    learn(&mut trainer, GIUOCO);
    trainer.set_amount(Amount::Everything).unwrap();

    assert_eq!(practise(&mut trainer, GIUOCO).step, 7);
    let started = trainer.start_opening_practice("italian-game").unwrap();
    let last = play_from_memory(&mut trainer, started).pop().unwrap();
    assert_eq!(last.step, 7);

    assert_eq!(learn(&mut trainer, GIUOCO).step, 11);
    assert_eq!(practise(&mut trainer, GIUOCO).step, 11);
}

#[test]
fn lowering_the_amount_loses_nothing() {
    let mut trainer = trainer_at(Amount::Everything);
    learn(&mut trainer, GIUOCO);
    trainer.set_amount(Amount::ALittle).unwrap();

    assert_eq!(practise(&mut trainer, GIUOCO).step, 11);
    assert_eq!(learn(&mut trainer, GIUOCO).step, 11, "learning it again");
    assert_eq!(learn(&mut trainer, PHILIDOR).step, 7, "a new line is short");
    assert_eq!(practise(&mut trainer, GIUOCO).step, 11);
}

#[test]
fn learned_length_survives_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut first = Trainer::open(environment(&database)).unwrap();
    learn(&mut first, GIUOCO);
    drop(first);

    let mut second = Trainer::open(environment(&database)).unwrap();
    second.set_amount(Amount::Everything).unwrap();
    assert_eq!(practise(&mut second, GIUOCO).step, 7);
}

#[test]
fn learning_the_rest_makes_the_line_due_the_next_day() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    learn(&mut trainer, GIUOCO);
    calendar.advance(1);
    assert_eq!(practise(&mut trainer, GIUOCO).returns_in_days, Some(3));

    trainer.set_amount(Amount::More).unwrap();
    assert!(
        trainer.due_lines().unwrap().is_empty(),
        "keeps its schedule"
    );
    assert_eq!(learn(&mut trainer, GIUOCO).returns_in_days, Some(1));
    calendar.advance(1);
    assert_eq!(practise(&mut trainer, GIUOCO).returns_in_days, Some(3));
    let again = learn(&mut trainer, GIUOCO);
    assert_eq!(again.returns_in_days, Some(3), "nothing new was learned");
}

#[test]
fn equal_lines_count_as_one() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    assert_eq!(italian_count(&trainer), (3, 0));
    learn(&mut trainer, FRIED_LIVER);
    assert_eq!(italian_count(&trainer), (3, 1));

    // Both end on 4. Ng5, so the other one is already learned.
    let again = learn(&mut trainer, POLERIO);
    assert_eq!(again.line.as_deref(), Some(FRIED_LIVER));
    let practised = practise(&mut trainer, POLERIO);
    assert_eq!(practised.line.as_deref(), Some(FRIED_LIVER));
    assert_eq!(italian_count(&trainer), (3, 1));
    calendar.advance(1);
    assert_eq!(trainer.due_lines().unwrap(), [FRIED_LIVER]);
}

#[test]
fn the_player_may_choose_the_less_common_of_equal_lines() {
    let mut trainer = trainer();
    assert_eq!(
        learn(&mut trainer, POLERIO).line.as_deref(),
        Some(POLERIO),
        "none of them is learned yet"
    );
    assert_eq!(italian_count(&trainer), (3, 1));
    let practised = practise(&mut trainer, FRIED_LIVER);
    assert_eq!(practised.line.as_deref(), Some(POLERIO));
}

#[test]
fn equal_lines_part_when_the_amount_is_raised() {
    let mut trainer = trainer();
    learn(&mut trainer, FRIED_LIVER);

    trainer.set_amount(Amount::More).unwrap();
    assert_eq!(italian_count(&trainer), (3, 1), "still equal");
    let rest = learn(&mut trainer, POLERIO);
    assert_eq!((rest.line.as_deref(), rest.step), (Some(FRIED_LIVER), 9));

    trainer.set_amount(Amount::Everything).unwrap();
    assert_eq!(italian_count(&trainer), (4, 1));
    let started = trainer.start_practice(POLERIO).unwrap();
    assert_eq!(started.mode, Mode::Learn, "it is not learned");
    assert_eq!(started.line.as_deref(), Some(POLERIO));
}

#[test]
fn equal_lines_stay_one_when_the_amount_is_raised_and_lowered() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    learn(&mut trainer, FRIED_LIVER);
    trainer.set_amount(Amount::More).unwrap();
    learn(&mut trainer, FRIED_LIVER);
    trainer.set_amount(Amount::ALittle).unwrap();

    // Learned to 5. exd5, where the two Lines are still equal.
    let practised = practise(&mut trainer, POLERIO);
    assert_eq!(
        (practised.line.as_deref(), practised.step),
        (Some(FRIED_LIVER), 9)
    );
    learn(&mut trainer, POLERIO);
    calendar.advance(1);
    assert_eq!(trainer.due_lines().unwrap(), [FRIED_LIVER]);
}

#[test]
fn a_line_that_parts_from_a_longer_learned_one_can_still_be_learned() {
    let mut trainer = trainer_at(Amount::Everything);
    learn(&mut trainer, FRIED_LIVER);
    trainer.set_amount(Amount::ALittle).unwrap();
    let view = learn(&mut trainer, POLERIO);
    assert_eq!((view.line.as_deref(), view.step), (Some(POLERIO), 7));
}

#[test]
fn a_due_session_keeps_the_learned_lengths_when_the_amount_changes() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    learn(&mut trainer, GIUOCO);
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);

    let started = trainer.start_due_practice().unwrap().unwrap();
    trainer.set_amount(Amount::Everything).unwrap();
    assert_eq!(
        play_from_memory(&mut trainer, started).pop().unwrap().step,
        7
    );
    let next = trainer.next_due_line().unwrap().unwrap();
    assert_eq!(play_from_memory(&mut trainer, next).pop().unwrap().step, 7);
}

/// Version 0.1.x knew nothing about amounts, so its players learned whole Lines.
#[test]
fn progress_from_before_amounts_is_learned_to_the_end() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let old = rusqlite::Connection::open(&database).unwrap();
    old.execute_batch(
        "CREATE TABLE learned_line (
            line_id TEXT PRIMARY KEY,
            learned_on TEXT NOT NULL,
            wrong_moves INTEGER NOT NULL DEFAULT 0,
            interval_days INTEGER NOT NULL DEFAULT 1,
            due_on TEXT NOT NULL DEFAULT ''
        ) STRICT;
        CREATE TABLE settings (
            id INTEGER PRIMARY KEY CHECK (id = 1),
            sound_on INTEGER NOT NULL DEFAULT 1,
            update_checks_on INTEGER NOT NULL DEFAULT 1,
            level TEXT NOT NULL DEFAULT 'beginner'
        ) STRICT;
        INSERT INTO settings DEFAULT VALUES;
        INSERT INTO learned_line (line_id, learned_on, interval_days, due_on) VALUES
            ('italian-giuoco-pianissimo', '2025-12-01', 7, '2026-01-01'),
            ('italian-fried-liver', '2025-12-01', 7, '2026-01-01'),
            ('italian-polerio', '2025-12-01', 7, '2026-01-01'),
            ('italian-philidor', '2025-12-01', 7, '2026-01-02');
        PRAGMA user_version = 6;",
    )
    .unwrap();
    drop(old);

    let mut trainer = Trainer::open(environment(&database)).unwrap();
    assert_eq!(trainer.level().unwrap(), Level::Beginner);
    assert_eq!(italian_count(&trainer), (3, 3));
    assert_eq!(
        trainer.due_lines().unwrap().len(),
        3,
        "nothing learned is lost"
    );
    for (line, end) in [(GIUOCO, 11), (FRIED_LIVER, 11), (POLERIO, 13)] {
        let last = practise(&mut trainer, line);
        assert_eq!((last.line.as_deref(), last.step), (Some(line), end));
        assert_eq!(last.returns_in_days, Some(14));
    }
    let again = learn(&mut trainer, GIUOCO);
    assert_eq!((again.step, again.returns_in_days), (11, Some(14)));
    trainer.set_amount(Amount::Everything).unwrap();
    assert_eq!(italian_count(&trainer), (4, 4));
}

#[test]
fn a_session_keeps_its_length_when_the_amount_changes() {
    let mut trainer = trainer();
    let mut view = trainer.start_learning(GIUOCO).unwrap();
    trainer.set_amount(Amount::Everything).unwrap();
    while view.turn != Turn::Complete {
        view = common::follow_arrow(&mut trainer, &view);
    }
    assert_eq!(view.step, 7);
    assert_eq!(practise(&mut trainer, GIUOCO).step, 7);
}
