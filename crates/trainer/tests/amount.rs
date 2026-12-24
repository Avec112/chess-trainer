mod common;

use common::{Calendar, environment, learn, opening, play_from_memory, trainer};
use trainer::{Amount, Content, Environment, Level, Mode, SessionView, Trainer};

const FRIED_LIVER: &str = "italian-fried-liver";
const DRAGON: &str = "sicilian-accelerated-dragon";

/// Practises a Learned Line and returns the last view.
fn practise(trainer: &mut Trainer, line: &str) -> SessionView {
    let started = trainer.start_practice(line).unwrap();
    assert_eq!(started.mode, Mode::Practice);
    play_from_memory(trainer, started).pop().unwrap()
}

/// The number of moves by White and Black in a whole Line.
fn end(trainer: &Trainer, line_id: &str) -> usize {
    let openings = trainer.openings().unwrap();
    let mut lines = openings
        .iter()
        .flat_map(|summary| &trainer.opening(&summary.id).unwrap().lines);
    lines.find(|line| line.id == line_id).unwrap().path.len() - 1
}

/// A Line that stops before its idea is shown leaves a beginner wondering what
/// comes next.
#[test]
fn every_line_is_taught_to_its_end_whatever_the_level_and_amount() {
    for level in Level::ALL {
        for amount in [
            Amount::FollowLevel,
            Amount::ALittle,
            Amount::More,
            Amount::Everything,
        ] {
            let mut trainer = trainer();
            trainer.set_level(level).unwrap();
            trainer.set_amount(amount).unwrap();
            for line in [FRIED_LIVER, DRAGON] {
                let end = end(&trainer, line);
                assert_eq!(learn(&mut trainer, line).step, end, "{level:?} {amount:?}");
                assert_eq!(practise(&mut trainer, line).step, end);
            }
        }
    }
}

#[test]
fn a_beginner_sees_the_point_of_the_opening() {
    let mut trainer = trainer();
    for (line, point) in [(FRIED_LIVER, "Nc3"), (DRAGON, "O-O")] {
        let view = learn(&mut trainer, line);
        assert_eq!(view.position.last_move.unwrap().san, point);
    }
}

#[test]
fn changing_the_amount_loses_nothing() {
    let mut trainer = trainer();
    trainer.set_amount(Amount::Everything).unwrap();
    learn(&mut trainer, FRIED_LIVER);
    let learned = trainer.learned_lines().unwrap();
    trainer.set_amount(Amount::ALittle).unwrap();
    assert_eq!(trainer.learned_lines().unwrap(), learned);
    let end = end(&trainer, FRIED_LIVER);
    assert_eq!(practise(&mut trainer, FRIED_LIVER).step, end);
}

fn open_with(environment: Environment, moves: &str) -> Trainer {
    // The id of the Opening is its first Line's moves, which change here.
    let file = opening("white", &[("a", moves)]);
    let content = Content {
        openings: &[&file],
        ..Content::default()
    };
    Trainer::with_content(environment, content).unwrap()
}

#[test]
fn the_rest_of_a_line_that_became_longer_is_offered() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut before = open_with(environment(&database), "e4 e5 Nf3");
    learn(&mut before, "a");
    assert_eq!(before.start_screen().unwrap().line_to_learn, None);
    drop(before);

    let mut after = open_with(environment(&database), "e4 e5 Nf3 Nc6 Bc4");
    assert_eq!(practise(&mut after, "a").step, 3, "as far as it is learned");
    let suggestion = after.start_screen().unwrap().line_to_learn.unwrap();
    assert_eq!((suggestion.line.as_str(), suggestion.is_rest), ("a", true));
    let summary = after.openings().unwrap().remove(0);
    assert_eq!(summary.learned_lines, 1);
    assert!(after.guide(&summary.id).unwrap().lines[0].has_rest);
    assert_eq!(learn(&mut after, "a").step, 5);
    assert_eq!(after.start_screen().unwrap().line_to_learn, None);
    assert_eq!(practise(&mut after, "a").step, 5);
}

/// Also when the app suggests no more Lines in the Opening.
#[test]
fn the_rest_is_offered_outside_the_number_of_lines() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let open = |last: &str| {
        let replies = ["e5", "c5", "e6", "c6", "d6"].map(|san| (san, format!("e4 {san} Nf3")));
        let mut lines: Vec<_> = replies
            .iter()
            .map(|(id, moves)| (*id, moves.as_str()))
            .collect();
        lines.push(("d5", last));
        let content = Content {
            openings: &[&opening("white", &lines)],
            ..Content::default()
        };
        Trainer::with_content(environment(&database), content).unwrap()
    };
    let mut before = open("e4 d5 exd5");
    for line in ["e5", "c5", "e6", "c6", "d6", "d5"] {
        learn(&mut before, line);
    }
    assert_eq!(before.start_screen().unwrap().line_to_learn, None);
    drop(before);

    let rest = open("e4 d5 exd5 Qxd5 Nc3").start_screen().unwrap();
    let rest = rest.line_to_learn.unwrap();
    assert_eq!((rest.line.as_str(), rest.is_rest), ("d5", true));
}

#[test]
fn learning_the_rest_makes_the_line_due_the_next_day() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut before = open_with(calendar.environment(&database), "e4 e5 Nf3");
    learn(&mut before, "a");
    calendar.advance(1);
    assert_eq!(practise(&mut before, "a").returns_in_days, Some(3));
    drop(before);

    let mut after = open_with(calendar.environment(&database), "e4 e5 Nf3 Nc6 Bc4");
    assert!(after.due_lines().unwrap().is_empty(), "keeps its schedule");
    assert_eq!(learn(&mut after, "a").returns_in_days, Some(1));
    calendar.advance(1);
    assert_eq!(practise(&mut after, "a").returns_in_days, Some(3));
    let again = learn(&mut after, "a");
    assert_eq!(again.returns_in_days, Some(3), "nothing new was learned");
}

/// Version 0.1.x did not store how far a Line was learned. Its players learned
/// whole Lines, some of which were shorter.
#[test]
fn progress_from_version_0_1_goes_as_far_as_the_lines_went_then() {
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
            ('scandinavian-nf3', '2025-12-01', 7, '2026-01-01');
        PRAGMA user_version = 6;",
    )
    .unwrap();
    drop(old);

    let mut trainer = Trainer::open(environment(&database)).unwrap();
    assert_eq!(trainer.level().unwrap(), Level::Beginner);
    assert_eq!(trainer.due_lines().unwrap().len(), 3);
    for (line, learned_to, has_rest) in [
        ("italian-giuoco-pianissimo", 11, false),
        (FRIED_LIVER, 11, true),
        ("scandinavian-nf3", 8, true),
    ] {
        let last = practise(&mut trainer, line);
        assert_eq!((last.step, last.returns_in_days), (learned_to, Some(14)));
        assert_eq!(end(&trainer, line) > learned_to, has_rest, "{line}");
    }
}
