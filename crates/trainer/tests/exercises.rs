mod common;

use std::{collections::HashSet, path::Path};

use common::{Calendar, environment, learn, trainer};
use trainer::{
    Content, ExerciseFile, ExerciseView, Level, Motif, MotifSummary, MoveOutcome, Side, Trainer,
    TrainerError, Turn,
};

const MATE: Motif = Motif::MateInOne;
const ROWS: &str = include_str!("../../../content/exercises/mate-in-one-beginner.csv");

fn trainer_with(rows: &str) -> Result<Trainer, TrainerError> {
    let content = Content {
        exercises: &[ExerciseFile {
            motif: MATE,
            level: Level::Beginner,
            rows,
        }],
        ..Content::default()
    };
    Trainer::with_content(environment(":memory:"), content)
}

/// The row a shipped Beginner Exercise comes from: its id and the solution.
fn row(view: &ExerciseView) -> (&'static str, &'static str) {
    let last = view.position.last_move.as_ref().unwrap();
    let mut found = ROWS.lines().filter_map(|row| {
        let (id, rest) = row.split_once(',').unwrap();
        let (before, solution) = rest.split_once(',').unwrap().1.split_once(' ').unwrap();
        let fits = before[..4] == format!("{}{}", last.from, last.to)
            && (view.turn == Turn::Complete
                || view
                    .legal_moves
                    .iter()
                    .any(|m| m.from == solution[..2] && m.to == solution[2..4]));
        fits.then_some((id, solution))
    });
    let row = found.next().unwrap();
    assert_eq!(found.next(), None);
    row
}

fn play_right(trainer: &mut Trainer, view: &ExerciseView) -> ExerciseView {
    let (_, solution) = row(view);
    let result = trainer
        .play_exercise_move(&solution[..2], &solution[2..4], 1500)
        .unwrap();
    assert_eq!(result.outcome, MoveOutcome::Correct);
    result.exercise
}

/// Plays a move that does not mate. The shipped Exercises used here have one
/// mate, or more that all come from the same square.
fn play_wrong(trainer: &mut Trainer, view: &ExerciseView) -> ExerciseView {
    let (_, solution) = row(view);
    let mut moves = view.legal_moves.iter();
    let wrong = moves.find(|m| m.from != solution[..2]).unwrap();
    let result = trainer
        .play_exercise_move(&wrong.from, &wrong.to, 1500)
        .unwrap();
    assert!(matches!(result.outcome, MoveOutcome::WrongMove { .. }));
    result.exercise
}

/// Plays a session right, except the Exercise with the id `missed`, and returns
/// the ids in the order they were asked.
fn play_all(trainer: &mut Trainer, missed: Option<&str>) -> Vec<&'static str> {
    let mut seen = vec![];
    let mut next = trainer.start_exercises(MATE).unwrap();
    while let Some(view) = next {
        let id = row(&view).0;
        if Some(id) == missed && !seen.contains(&id) {
            play_wrong(trainer, &view);
        }
        play_right(trainer, &view);
        seen.push(id);
        next = trainer.next_exercise().unwrap();
    }
    seen
}

fn summary(trainer: &Trainer) -> MotifSummary {
    trainer.motifs().unwrap().remove(0)
}

/// What is stored about the tries, in order.
fn stored(database: &Path) -> Vec<(String, String, String, bool, u32)> {
    let database = rusqlite::Connection::open(database).unwrap();
    let mut query = database
        .prepare(
            "SELECT exercise_id, motif, tried_on, is_right, millis FROM exercise_try ORDER BY id",
        )
        .unwrap();
    query
        .query_map((), |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn every_level_has_twenty_exercises_and_two_examples_that_mate() {
    let mut trainer = trainer();
    for level in Level::ALL {
        trainer.set_level(level).unwrap();
        let expected = MotifSummary {
            motif: MATE,
            total: 20,
            solved: 0,
            is_started: false,
        };
        assert_eq!(trainer.motifs().unwrap(), [expected]);
    }
    // Opening the Trainer has checked that they are legal and mate.
    let examples = trainer.examples(MATE);
    let moves = examples
        .iter()
        .map(|example| example.next_move.san.as_str());
    assert_eq!(moves.collect::<Vec<_>>(), ["Rd8#", "Qxh7#"]);
    for example in examples {
        assert!(!example.next_move.explanation.is_empty());
        assert!(example.position.last_move.is_some());
    }
}

#[test]
fn an_exercise_starts_after_the_opponents_last_move() {
    let rows = "a,7k/p5pp/8/8/8/8/4Q1PP/3R2K1 b - - 0 1,a7a6 d1d8";
    let mut trainer = trainer_with(rows).unwrap();
    let view = trainer.start_exercises(MATE).unwrap().unwrap();

    assert_eq!((view.side, view.turn), (Side::White, Turn::Player));
    assert_eq!(view.position.last_move.as_ref().unwrap().san, "a6");
    assert_eq!((&view.next_move, &view.highlight), (&None, &None));
    assert_eq!((view.progress.number, view.progress.total), (Some(1), 1));
}

#[test]
fn every_move_that_mates_is_right() {
    let rows = "a,7k/p5pp/8/8/8/8/4Q1PP/3R2K1 b - - 0 1,a7a6 d1d8";
    for (from, to, san) in [("d1", "d8", "Rd8#"), ("e2", "e8", "Qe8#")] {
        let mut trainer = trainer_with(rows).unwrap();
        trainer.start_exercises(MATE).unwrap();
        let result = trainer.play_exercise_move(from, to, 0).unwrap();
        assert_eq!(result.outcome, MoveOutcome::Correct);
        assert_eq!(result.exercise.turn, Turn::Complete);
        assert_eq!(result.exercise.position.last_move.unwrap().san, san);
        assert_eq!(result.exercise.progress.right_first_try, 1);

        // Nothing more can be played.
        let again = trainer.play_exercise_move(from, to, 0).unwrap();
        assert_eq!(again.outcome, MoveOutcome::Illegal);
    }
}

#[test]
fn a_promotion_that_only_mates_as_a_knight_is_right() {
    let rows = "a,6br/5Ppk/7p/p7/8/8/8/6K1 b - - 0 1,a5a4 f7f8n";
    let mut trainer = trainer_with(rows).unwrap();
    let view = trainer.start_exercises(MATE).unwrap().unwrap();
    assert!(view.legal_moves.iter().any(|m| m.to == "f8"));

    let result = trainer.play_exercise_move("f7", "f8", 0).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Correct);
    let last_move = result.exercise.position.last_move.unwrap();
    assert_eq!(last_move.san, "f8=N#");
}

#[test]
fn a_wrong_move_is_taken_back_with_the_same_hints_as_in_snapshots() {
    let mut trainer = trainer();
    let view = trainer.start_exercises(MATE).unwrap().unwrap();
    let solution = row(&view).1;

    let first = play_wrong(&mut trainer, &view);
    assert_eq!(first.position, view.position);
    assert_eq!((first.next_move, first.highlight), (None, None));

    let second = play_wrong(&mut trainer, &view);
    assert_eq!(second.next_move, None);
    assert_eq!(second.highlight.as_deref(), Some(&solution[..2]));

    let third = play_wrong(&mut trainer, &view);
    assert_eq!(third.next_move.unwrap().to, solution[2..4]);

    let result = trainer.play_exercise_move("a1", "a1", 0).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Illegal);
    assert_eq!(result.exercise.wrong_moves, 3);

    let done = play_right(&mut trainer, &view);
    assert_eq!((done.next_move, done.highlight), (None, None));
}

#[test]
fn a_missed_exercise_returns_at_the_end_until_it_is_right() {
    let mut trainer = trainer();
    let missed = trainer.start_exercises(MATE).unwrap().unwrap();
    play_wrong(&mut trainer, &missed);
    // It cannot be skipped.
    let same = trainer.next_exercise().unwrap().unwrap();
    assert_eq!(same.position, missed.position);
    play_right(&mut trainer, &missed);
    for number in 2..=10 {
        let view = trainer.next_exercise().unwrap().unwrap();
        assert_eq!(view.progress.number, Some(number));
        play_right(&mut trainer, &view);
    }

    for (wrong_moves, left) in [(1, 1), (0, 0)] {
        let again = trainer.next_exercise().unwrap().unwrap();
        assert_eq!(again.position, missed.position);
        assert_eq!(again.progress.number, None);
        for _ in 0..wrong_moves {
            play_wrong(&mut trainer, &again);
        }
        let done = play_right(&mut trainer, &again);
        assert_eq!(done.progress.left, left);
        assert_eq!(
            (done.progress.right_first_try, done.progress.total),
            (9, 10)
        );
    }
    assert_eq!(trainer.next_exercise().unwrap(), None);
}

#[test]
fn each_first_try_is_stored_until_progress_is_reset() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    let missed = trainer.start_exercises(MATE).unwrap().unwrap();
    let missed_id = row(&missed).0;
    play_wrong(&mut trainer, &missed);
    play_wrong(&mut trainer, &missed);
    play_right(&mut trainer, &missed);
    let next = trainer.next_exercise().unwrap().unwrap();
    let next_id = row(&next).0;
    play_right(&mut trainer, &next);

    let entry = |id: &str, is_right| {
        let text = |text: &str| text.to_owned();
        (
            text(id),
            text("mate-in-one"),
            text("2026-01-01"),
            is_right,
            1500,
        )
    };
    assert_eq!(
        stored(&database),
        [entry(missed_id, false), entry(next_id, true)]
    );
    // The tries last until the next time the app is opened.
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    let progress = summary(&trainer);
    assert_eq!((progress.solved, progress.is_started), (1, true));

    trainer.reset_progress().unwrap();
    assert_eq!(stored(&database), []);
    let progress = summary(&trainer);
    assert_eq!((progress.solved, progress.is_started), (0, false));
    assert!(matches!(
        trainer.next_exercise(),
        Err(TrainerError::NoSession)
    ));
}

#[test]
fn new_then_missed_then_oldest_exercises_come_first() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    let first = play_all(&mut trainer, None);
    assert_eq!(first.len(), 10);

    calendar.advance(1);
    let all: HashSet<_> = ROWS.lines().map(|row| &row[..5]).collect();
    let new = all.iter().find(|id| !first.contains(id)).copied();
    let second = play_all(&mut trainer, new);
    // The missed one was asked twice, and nothing from the day before.
    assert_eq!(second.len(), 11);
    assert!(second.iter().all(|id| !first.contains(id)));
    assert_eq!(summary(&trainer).solved, 19);

    calendar.advance(1);
    let third = play_all(&mut trainer, None);
    assert!(third.contains(&new.unwrap()));
    let old = third.iter().filter(|id| first.contains(id));
    assert_eq!(old.count(), 9);
    assert_eq!(summary(&trainer).solved, 20);
}

#[test]
fn exercises_follow_the_level() {
    let mut trainer = trainer();
    play_all(&mut trainer, None);
    trainer.set_level(Level::Experienced).unwrap();
    let progress = summary(&trainer);
    assert_eq!((progress.solved, progress.total), (0, 20));
    // The examples are not shown again.
    assert!(progress.is_started);
}

#[test]
fn exercises_and_lines_replace_each_other() {
    let mut trainer = trainer();
    trainer.start_exercises(MATE).unwrap();
    learn(&mut trainer, "italian-philidor");
    assert!(matches!(
        trainer.play_exercise_move("e2", "e4", 0),
        Err(TrainerError::NoSession)
    ));
    trainer.start_exercises(MATE).unwrap();
    assert!(matches!(
        trainer.play_move("e2", "e4"),
        Err(TrainerError::NoSession)
    ));
}

#[test]
fn without_exercises_no_session_starts() {
    let mut trainer = trainer_with("").unwrap();
    assert_eq!(trainer.start_exercises(MATE).unwrap(), None);
}

#[test]
fn exercises_that_are_illegal_or_do_not_mate_are_rejected() {
    let start = "7k/p5pp/8/8/8/8/4Q1PP/3R2K1 b - - 0 1";
    for row in [
        "a,not a position,a7a6 d1d8".to_owned(),
        format!("a,{start},a7a6 d1e8"),
        format!("a,{start},a7a6 d1d7"),
        format!("a,{start},a7a6"),
        "a".to_owned(),
    ] {
        let error = trainer_with(&row).err().map(|error| error.to_string());
        let expected = "exercise a: is not a legal move by the opponent and then mate";
        assert_eq!(error.as_deref(), Some(expected), "{row}");
    }
}
