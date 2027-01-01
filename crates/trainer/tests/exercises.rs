mod common;

use std::{collections::HashSet, path::Path};

use common::{Calendar, environment, learn, trainer};
use trainer::{
    Content, ExerciseFile, ExerciseView, Level, Motif, MotifSummary, MoveOutcome, Side, StepKind,
    Trainer, TrainerError, Turn,
};

const MATE: Motif = Motif::MateInOne;
const MATE_IN_TWO: Motif = Motif::MateInTwo;
const DEFEND: Motif = Motif::DefendAgainstMate;
const FORK: Motif = Motif::Fork;
const ROWS: &str = include_str!("../../../content/exercises/mate-in-one-beginner.csv");

/// Two rooks drive the king to the edge. The first move is Ra7+.
const TWO_ROOKS: &str = "a,8/5k2/1R6/8/8/8/8/R5K1 b - - 0 1,f7e7 a1a7 e7e8 b6b8";

/// Black threatens Rd1#, and only h3 stops it. The opponent's last move is not
/// known.
const BACK_RANK: &str = "a,3r4/Rb3ppk/8/8/7p/2P5/PP3PPP/7K w - - 0 1,h2h3";

/// A knight forks the king and a rook, and takes the rook.
const KNIGHT_FORK: &str = "a,r3k3/pp3ppp/3b4/3N4/8/8/PP3PPP/5RK1 b - - 0 1,d6c5 d5c7 e8d7 c7a8";

fn trainer_with(rows: &str) -> Result<Trainer, TrainerError> {
    trainer_for(MATE, rows)
}

fn trainer_for(motif: Motif, rows: &str) -> Result<Trainer, TrainerError> {
    let content = Content {
        exercises: &[ExerciseFile {
            motif,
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
    let mut next = trainer.start_exercises(Some(MATE)).unwrap();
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
    trainer.exercises_screen().unwrap().motifs.remove(0)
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
fn every_level_has_twenty_exercises_and_two_examples() {
    let mut trainer = trainer();
    for level in Level::ALL {
        trainer.set_level(level).unwrap();
        let motifs = trainer.exercises_screen().unwrap().motifs;
        assert_eq!(
            motifs.iter().map(|it| it.motif).collect::<Vec<_>>(),
            Motif::ALL
        );
        for it in motifs {
            // Those from the player's own games do not ship in the app.
            let total = if it.motif == Motif::YourGames { 0 } else { 20 };
            assert_eq!((it.total, it.fetched, it.solved), (total, 0, 0));
            assert_eq!((it.returns_in_days, it.is_started), (None, false));
        }
    }
    // Opening the Trainer has checked that they are legal and solve the Motif.
    let two_rooks = ["Ra7+", "Ke8", "Rb8#"];
    let queen = ["Qxd8+", "Rxd8", "Rxd8#"];
    // The threat comes before the defence.
    for (motif, expected) in [
        (MATE, [&["Rd8#"][..], &["Qxh7#"]]),
        (MATE_IN_TWO, [&two_rooks, &queen]),
        (DEFEND, [&["Rd1#", "h3"], &["Qg2#", "Nxf3"]]),
        (FORK, [&["Nc7+", "Kd7", "Nxa8"], &["e5", "Be7", "exf6"]]),
        (
            Motif::Pin,
            [&["Bc4", "Qxc4", "Qxc4+"], &["Re1", "Kf7", "Rxe5"]],
        ),
        (
            Motif::Skewer,
            [&["Re1+", "Kf6", "Rxe8"], &["Bf3", "Qd8", "Bxa8"]],
        ),
        (
            Motif::DiscoveredAttack,
            [&["Bxh7+", "Kxh7", "Qxd4"], &["Nc4+", "Be6", "Nxb6"]],
        ),
    ] {
        let examples = trainer.examples(motif);
        assert_eq!(examples.len(), 2);
        for (example, expected) in examples.into_iter().zip(expected) {
            let moves = example.steps.iter().map(|step| &step.next_move);
            assert!(moves.clone().all(|played| !played.explanation.is_empty()));
            assert_eq!(
                moves.map(|played| &played.san).collect::<Vec<_>>(),
                expected
            );
            // Each step starts where the one before it ended.
            for steps in example.steps.windows(2) {
                if steps[0].kind == StepKind::Threat {
                    assert_eq!(steps[0].position, steps[1].position);
                    continue;
                }
                let last = steps[1].position.last_move.as_ref().unwrap();
                assert_eq!(last.san, steps[0].next_move.san);
            }
        }
    }
}

#[test]
fn an_exercise_starts_after_the_opponents_last_move() {
    let rows = "a,7k/p5pp/8/8/8/8/4Q1PP/3R2K1 b - - 0 1,a7a6 d1d8";
    let mut trainer = trainer_with(rows).unwrap();
    let view = trainer.start_exercises(Some(MATE)).unwrap().unwrap();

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
        trainer.start_exercises(Some(MATE)).unwrap();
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
    let view = trainer.start_exercises(Some(MATE)).unwrap().unwrap();
    assert!(view.legal_moves.iter().any(|m| m.to == "f8"));

    // The player must find the knight.
    for to in ["f8", "f8q", "f8r"] {
        let result = trainer.play_exercise_move("f7", to, 0).unwrap();
        assert!(
            matches!(result.outcome, MoveOutcome::WrongMove { .. }),
            "{to}"
        );
    }
    for to in ["f8k", "f8p", "f8x", "f8nn", "f"] {
        let result = trainer.play_exercise_move("f7", to, 0).unwrap();
        assert_eq!(result.outcome, MoveOutcome::Illegal, "{to}");
    }
    let result = trainer.play_exercise_move("g1", "g2n", 0).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Illegal);

    let result = trainer.play_exercise_move("f7", "f8n", 0).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Correct);
    let last_move = result.exercise.position.last_move.unwrap();
    assert_eq!(last_move.san, "f8=N#");
}

#[test]
fn a_wrong_move_is_taken_back_with_the_same_hints_as_in_snapshots() {
    let mut trainer = trainer();
    let view = trainer.start_exercises(Some(MATE)).unwrap().unwrap();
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
    let missed = trainer.start_exercises(Some(MATE)).unwrap().unwrap();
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
    let missed = trainer.start_exercises(Some(MATE)).unwrap().unwrap();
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
fn new_exercises_come_before_the_oldest() {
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
    assert_eq!(third[0], new.unwrap());
    let old = third.iter().filter(|id| first.contains(id));
    assert_eq!(old.count(), 9);
    // The missed one has two more times to go.
    assert_eq!(summary(&trainer).solved, 19);
}

/// Exercises that share a position for each Motif, with the ids 0, 1 and so on.
/// The position tells the Motifs apart.
fn trainer_with_copies(calendar: &Calendar, database: &Path, counts: [usize; 3]) -> Trainer {
    let mate = "a,7k/p5pp/8/8/8/8/4Q1PP/3R2K1 b - - 0 1,a7a6 d1d8";
    let rows = [mate, TWO_ROOKS, BACK_RANK];
    let copies = |(row, count): (&str, usize)| {
        let copies = (0..count).map(|id| format!("{id}{}\n", &row[1..]));
        copies.collect::<String>()
    };
    let rows: Vec<_> = rows.into_iter().zip(counts).map(copies).collect();
    let files = Motif::ALL.into_iter().zip(&rows);
    let files: Vec<_> = files
        .map(|(motif, rows)| ExerciseFile {
            motif,
            level: Level::Beginner,
            rows,
        })
        .collect();
    let content = Content {
        exercises: &files,
        ..Content::default()
    };
    Trainer::with_content(calendar.environment(database), content).unwrap()
}

/// Solves an Exercise from `trainer_with_copies`, after a Wrong Move in each
/// step if it `is_missed`. The Motif must be secret until then if it `is_mixed`.
fn solve(trainer: &mut Trainer, view: &ExerciseView, is_missed: bool, is_mixed: bool) -> Motif {
    let ways = [
        (MATE, vec![("d1", "d2", "d1", "d8")]),
        (
            MATE_IN_TWO,
            vec![("b6", "b7", "a1", "a7"), ("a7", "b7", "b6", "b8")],
        ),
        (DEFEND, vec![("a7", "b7", "h2", "h3")]),
    ];
    let mut ways = ways.into_iter();
    let (motif, steps) = ways
        .find(|(_, steps)| {
            let mut moves = view.legal_moves.iter();
            moves.any(|m| (m.from.as_str(), m.to.as_str()) == (steps[0].0, steps[0].1))
        })
        .unwrap();
    let shown = (!is_mixed).then_some(motif);
    assert_eq!(view.motif, shown);
    for (wrong_from, wrong_to, from, to) in steps {
        if is_missed {
            let result = trainer.play_exercise_move(wrong_from, wrong_to, 0).unwrap();
            assert!(matches!(result.outcome, MoveOutcome::WrongMove { .. }));
            assert_eq!(result.exercise.motif, shown);
        }
        let result = trainer.play_exercise_move(from, to, 0).unwrap();
        assert_eq!(result.outcome, MoveOutcome::Correct);
        let is_solved = result.exercise.turn == Turn::Complete;
        assert_eq!(
            result.exercise.motif,
            if is_solved { Some(motif) } else { shown }
        );
        let replied = trainer.play_exercise_reply().unwrap();
        assert_eq!(replied.motif, result.exercise.motif);
    }
    motif
}

/// Plays a session, misses the first ones, and returns the Motifs in the order
/// they were asked, without those that returned.
fn play_copies(trainer: &mut Trainer, motif: Option<Motif>, missed: usize) -> Vec<Motif> {
    let mut motifs = vec![];
    let mut next = trainer.start_exercises(motif).unwrap();
    while let Some(view) = next {
        let is_missed = view.progress.number.is_some_and(|number| number <= missed);
        let solved = solve(trainer, &view, is_missed, motif.is_none());
        if view.progress.number.is_some() {
            motifs.push(solved);
        }
        next = trainer.next_exercise().unwrap();
    }
    motifs
}

#[test]
fn a_missed_exercise_returns_after_1_3_and_7_days() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = trainer_with_copies(&calendar, Path::new(":memory:"), [1, 0, 0]);
    // How many days pass, whether the try is a miss, and when it returns.
    for (days, is_missed, returns_in_days) in [
        (0, true, Some(1)),
        (1, false, Some(3)),
        (3, false, Some(7)),
        (7, false, None),
        // It is done, but there is nothing else to ask.
        (0, false, None),
        (0, true, Some(1)),
        (1, false, Some(3)),
        // A miss starts it over.
        (3, true, Some(1)),
        // Later than it was Due.
        (5, false, Some(3)),
        (4, false, Some(7)),
        (7, true, Some(1)),
        (1, false, Some(3)),
        (3, false, Some(7)),
        (7, false, None),
    ] {
        for _ in 0..days {
            calendar.advance(1);
            let left = summary(&trainer).returns_in_days;
            let start = trainer.start_exercises(Some(MATE)).unwrap();
            assert_eq!(start.is_none(), left.is_some());
        }
        assert_eq!(
            play_copies(&mut trainer, Some(MATE), usize::from(is_missed)),
            [MATE]
        );
        let progress = summary(&trainer);
        assert_eq!(progress.returns_in_days, returns_in_days);
        assert_eq!(progress.solved, usize::from(returns_in_days.is_none()));
    }
}

#[test]
fn a_try_before_an_exercise_is_due_does_not_count() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = trainer_with_copies(&calendar, Path::new(":memory:"), [1, 0, 0]);
    play_copies(&mut trainer, Some(MATE), 1);
    assert_eq!(summary(&trainer).due, 0);
    calendar.advance(1);
    assert_eq!(summary(&trainer).due, 1);
    let view = trainer.start_exercises(Some(MATE)).unwrap().unwrap();
    // The player turns the clock back.
    calendar.advance(-1);
    solve(&mut trainer, &view, false, false);
    let progress = summary(&trainer);
    assert_eq!((progress.solved, progress.returns_in_days), (0, Some(1)));
}

#[test]
fn a_session_has_due_then_new_then_the_oldest_exercises() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = trainer_with_copies(&calendar, &database, [14, 0, 0]);
    let mut session = |missed| {
        let before = stored(&database).len();
        play_copies(&mut trainer, Some(MATE), missed);
        let tries = stored(&database).split_off(before);
        tries.into_iter().map(|it| it.0).collect::<Vec<_>>()
    };
    let first = session(2);
    let (missed, done) = first.split_at(2);

    calendar.advance(1);
    let second = session(0);
    assert_eq!(second.len(), 10);
    assert!(second[..2].iter().all(|id| missed.contains(id)));
    let (new, old) = second[2..].split_at(4);
    assert!(new.iter().all(|id| !first.contains(id)));
    assert!(old.iter().all(|id| done.contains(id)));

    // Now the missed ones wait, and four were last asked the day before.
    let third = session(0);
    assert_eq!(third.len(), 10);
    assert!(third.iter().all(|id| !missed.contains(id)));
    let oldest = |id: &String| done.contains(id) && !old.contains(id);
    assert!(third[..4].iter().all(oldest));
}

#[test]
fn mixed_exercises_are_offered_once_two_motifs_are_started() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = trainer_with_copies(&calendar, Path::new(":memory:"), [1, 1, 1]);
    let offered = |trainer: &Trainer| trainer.exercises_screen().unwrap().mixed_exercises;
    assert!(!offered(&trainer));
    assert_eq!(trainer.start_exercises(None).unwrap(), None);
    play_copies(&mut trainer, Some(DEFEND), 0);
    assert!(!offered(&trainer));
    play_copies(&mut trainer, Some(MATE), 1);
    assert!(offered(&trainer));

    // Not while all of them wait to return.
    play_copies(&mut trainer, Some(DEFEND), 1);
    assert!(!offered(&trainer));
    assert_eq!(trainer.start_exercises(None).unwrap(), None);
    calendar.advance(1);
    assert!(offered(&trainer));

    trainer.reset_progress().unwrap();
    assert!(!offered(&trainer));
    let progress = summary(&trainer);
    assert_eq!((progress.solved, progress.returns_in_days), (0, None));
}

#[test]
fn mixed_exercises_take_turns_and_keep_the_motif_secret() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = trainer_with_copies(&calendar, &database, [12, 30, 30]);
    // All mates in one are done, and many mates in two are new.
    play_copies(&mut trainer, Some(MATE), 0);
    play_copies(&mut trainer, Some(MATE), 0);
    let view = trainer.start_exercises(Some(MATE_IN_TWO)).unwrap().unwrap();
    solve(&mut trainer, &view, true, false);

    calendar.advance(1);
    let before = stored(&database);
    // `solve` checks that the Motif is secret, also when a missed one returns.
    let motifs = play_copies(&mut trainer, None, 3);
    assert_eq!(motifs.len(), 10);
    // The missed one is Due.
    assert_eq!(motifs[0], MATE_IN_TWO);
    assert!(!motifs.contains(&DEFEND));
    let mates = motifs.iter().filter(|&&motif| motif == MATE).count();
    assert!((4..=5).contains(&mates));
    assert!(!motifs.windows(3).any(|it| it[0] == it[1] && it[1] == it[2]));

    let tries = stored(&database).split_off(before.len());
    let tries = tries.iter().map(|it| (it.1.as_str(), it.3));
    let expected = motifs.iter().enumerate();
    let expected = expected.map(|(index, motif)| (motif.name(), index >= 3));
    assert!(tries.eq(expected));
    assert_eq!(before.last().unwrap().0, stored(&database)[before.len()].0);
}

#[test]
fn today_counts_missed_exercises_that_have_returned_and_asks_only_those() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = trainer_with_copies(&calendar, &database, [30, 5, 5]);
    let due = |trainer: &Trainer| trainer.start_screen().unwrap().due_exercises;
    assert_eq!(due(&trainer), 0);
    assert_eq!(trainer.start_due_exercises().unwrap(), None);
    play_copies(&mut trainer, Some(MATE), 2);
    play_copies(&mut trainer, Some(DEFEND), 1);
    let mut missed: Vec<_> = stored(&database)
        .into_iter()
        .filter(|it| !it.3)
        .map(|it| (it.0, it.1))
        .collect();
    // They wait until the next day.
    assert_eq!(due(&trainer), 0);

    calendar.advance(1);
    assert_eq!(due(&trainer), 3);
    let before = stored(&database).len();
    let mut next = trainer.start_due_exercises().unwrap();
    assert_eq!(next.as_ref().unwrap().progress.total, 3);
    while let Some(view) = next {
        solve(&mut trainer, &view, false, true);
        next = trainer.next_exercise().unwrap();
    }
    let tries = stored(&database).split_off(before).into_iter();
    let mut asked: Vec<_> = tries.map(|it| (it.0, it.1)).collect();
    missed.sort();
    asked.sort();
    assert_eq!(asked, missed);
    assert_eq!(due(&trainer), 0);

    // Those at another Level are not asked, so they are not counted.
    calendar.advance(3);
    assert_eq!(due(&trainer), 3);
    trainer.set_level(Level::Experienced).unwrap();
    assert_eq!(due(&trainer), 0);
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
    trainer.start_exercises(Some(MATE)).unwrap();
    learn(&mut trainer, "italian-philidor");
    assert!(matches!(
        trainer.play_exercise_move("e2", "e4", 0),
        Err(TrainerError::NoSession)
    ));
    trainer.start_exercises(Some(MATE)).unwrap();
    assert!(matches!(
        trainer.play_move("e2", "e4"),
        Err(TrainerError::NoSession)
    ));
}

#[test]
fn without_exercises_no_session_starts() {
    let mut trainer = trainer_with("").unwrap();
    assert_eq!(trainer.start_exercises(Some(MATE)).unwrap(), None);
}

#[test]
fn mate_in_two_goes_on_with_the_opponents_reply() {
    let mut trainer = trainer_for(MATE_IN_TWO, TWO_ROOKS).unwrap();
    let start = trainer.start_exercises(Some(MATE_IN_TWO)).unwrap().unwrap();
    assert_eq!((start.turn, start.moves_left), (Turn::Player, 2));
    // Nothing happens on the player's turn.
    assert_eq!(trainer.play_exercise_reply().unwrap(), start);

    let result = trainer.play_exercise_move("a1", "a7", 0).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Correct);
    let waiting = result.exercise;
    assert_eq!((waiting.turn, waiting.moves_left), (Turn::Opponent, 1));
    assert_eq!(waiting.legal_moves, []);
    // Neither the player's next move nor the next Exercise comes before the reply.
    let early = trainer.play_exercise_move("e7", "e8", 0).unwrap();
    assert_eq!(early.outcome, MoveOutcome::Illegal);
    assert_eq!(trainer.next_exercise().unwrap().unwrap(), waiting);

    let replied = trainer.play_exercise_reply().unwrap();
    assert_eq!((replied.turn, replied.moves_left), (Turn::Player, 1));
    assert_eq!(replied.position.last_move.as_ref().unwrap().san, "Ke8");
    assert_eq!(trainer.play_exercise_reply().unwrap(), replied);

    let done = trainer.play_exercise_move("b6", "b8", 0).unwrap().exercise;
    assert_eq!((done.turn, done.moves_left), (Turn::Complete, 0));
    assert_eq!(done.progress.right_first_try, 1);
    assert_eq!(trainer.next_exercise().unwrap(), None);
}

#[test]
fn every_move_that_mates_solves_mate_in_two() {
    let rows = "a,7k/p5pp/8/8/8/8/4Q1PP/3R2K1 b - - 0 1,a7a6 d1d7 a6a5 d7d8";
    for last in [("d7", "d8"), ("e2", "e8")] {
        let mut trainer = trainer_for(MATE_IN_TWO, rows).unwrap();
        trainer.start_exercises(Some(MATE_IN_TWO)).unwrap();
        trainer.play_exercise_move("d1", "d7", 0).unwrap();
        trainer.play_exercise_reply().unwrap();
        let result = trainer.play_exercise_move(last.0, last.1, 0).unwrap();
        assert_eq!(result.outcome, MoveOutcome::Correct);
        assert_eq!(result.exercise.turn, Turn::Complete);
    }

    // Mate one move earlier than the solution is no Wrong Move.
    let mut trainer = trainer_for(MATE_IN_TWO, rows).unwrap();
    trainer.start_exercises(Some(MATE_IN_TWO)).unwrap();
    let result = trainer.play_exercise_move("e2", "e8", 0).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Correct);
    assert_eq!(result.exercise.turn, Turn::Complete);
    assert_eq!(result.exercise.progress.right_first_try, 1);
}

#[test]
fn a_wrong_move_in_either_step_is_one_miss_and_the_hints_start_over() {
    let right = [("a1", "a7"), ("b6", "b8")];
    let wrong = [("b6", "b7"), ("a7", "b7")];
    for missed_step in 0..2 {
        let folder = tempfile::tempdir().unwrap();
        let database = folder.path().join("progress.sqlite");
        let content = Content {
            exercises: &[ExerciseFile {
                motif: MATE_IN_TWO,
                level: Level::Beginner,
                rows: TWO_ROOKS,
            }],
            ..Content::default()
        };
        let mut trainer = Trainer::with_content(environment(&database), content).unwrap();
        trainer.start_exercises(Some(MATE_IN_TWO)).unwrap();
        for step in 0..2 {
            if step == missed_step {
                assert_eq!(stored(&database), []);
                for count in 1..=3 {
                    let (from, to) = wrong[step];
                    let result = trainer.play_exercise_move(from, to, 700).unwrap();
                    assert!(matches!(result.outcome, MoveOutcome::WrongMove { .. }));
                    let view = result.exercise;
                    assert_eq!(view.wrong_moves, count);
                    assert_eq!(view.highlight.is_some(), count >= 2);
                    let arrow = view.next_move.map(|next| (next.from, next.to));
                    let (from, to) = right[step];
                    let expected = (count == 3).then(|| (from.to_owned(), to.to_owned()));
                    assert_eq!(arrow, expected);
                }
            }
            let (from, to) = right[step];
            trainer.play_exercise_move(from, to, 1500).unwrap();
            let view = trainer.play_exercise_reply().unwrap();
            assert_eq!((view.next_move, view.highlight), (None, None));
        }
        let tries = stored(&database);
        assert_eq!(tries.len(), 1);
        assert_eq!((tries[0].3, tries[0].4), (false, 700));

        // It returns, and then being right is not stored.
        let again = trainer.next_exercise().unwrap().unwrap();
        assert_eq!((again.progress.number, again.moves_left), (None, 2));
        for (from, to) in right {
            trainer.play_exercise_move(from, to, 1500).unwrap();
            trainer.play_exercise_reply().unwrap();
        }
        assert_eq!(trainer.next_exercise().unwrap(), None);
        assert_eq!(stored(&database).len(), 1);
    }
}

#[test]
fn mate_in_two_is_stored_when_it_is_solved() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    let rows = include_str!("../../../content/exercises/mate-in-two-beginner.csv");
    let view = trainer.start_exercises(Some(MATE_IN_TWO)).unwrap().unwrap();
    let last = view.position.last_move.unwrap();
    let mut rows = rows.lines().map(|row| {
        let moves = row.rsplit(',').next().unwrap();
        moves.split(' ').collect::<Vec<_>>()
    });
    let is_legal = |uci: &str| {
        let mut moves = view.legal_moves.iter();
        moves.any(|m| (m.from.as_str(), m.to.as_str()) == (&uci[..2], &uci[2..4]))
    };
    let moves = rows
        .find(|moves| moves[0][..4] == format!("{}{}", last.from, last.to) && is_legal(moves[1]))
        .unwrap();

    let mut play = |uci: &str, millis| {
        let result = trainer.play_exercise_move(&uci[..2], &uci[2..4], millis);
        assert_eq!(result.unwrap().outcome, MoveOutcome::Correct);
        trainer.play_exercise_reply().unwrap()
    };
    let replied = play(moves[1], 1500);
    assert_eq!(replied.turn, Turn::Player);
    assert_eq!(stored(&database), []);
    play(moves[3], 4000);
    let tries = stored(&database);
    assert_eq!(tries.len(), 1);
    assert_eq!(
        (tries[0].1.as_str(), tries[0].3, tries[0].4),
        ("mate-in-two", true, 4000)
    );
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
        let expected = "exercise a: its moves are not legal, or do not solve it";
        assert_eq!(error.as_deref(), Some(expected), "{row}");
    }
}

#[test]
fn mate_in_two_needs_two_moves_that_end_in_mate() {
    for moves in [
        "f7e7 a1a7",
        "f7e7 a1a7 e7e8",
        "f7e7 a1a7 e7e8 b6b7",
        "f7e7 a1a7 e7e6 b6b8",
    ] {
        let row = format!("a,8/5k2/1R6/8/8/8/8/R5K1 b - - 0 1,{moves}");
        assert!(trainer_for(MATE_IN_TWO, &row).is_err(), "{moves}");
    }
    // Mate in one has its own number of moves.
    assert!(trainer_with(TWO_ROOKS).is_err());
}

#[test]
fn a_defence_starts_with_or_without_the_opponents_last_move() {
    let known = "a,5r2/Rb3ppk/8/8/7p/2P5/PP3PPP/7K b - - 0 1,f8d8 h2h3";
    for (rows, last_move) in [(BACK_RANK, None), (known, Some("Rd8"))] {
        let mut trainer = trainer_for(DEFEND, rows).unwrap();
        let view = trainer.start_exercises(Some(DEFEND)).unwrap().unwrap();
        assert_eq!((view.side, view.turn), (Side::White, Turn::Player));
        assert_eq!(view.moves_left, 1);
        let last = view.position.last_move.as_ref();
        assert_eq!(last.map(|played| played.san.as_str()), last_move);

        let result = trainer.play_exercise_move("h2", "h3", 0).unwrap();
        assert_eq!(result.outcome, MoveOutcome::Correct);
        assert_eq!(result.allowed_mate, None);
        assert_eq!(result.exercise.turn, Turn::Complete);
        assert_eq!(result.exercise.position.last_move.unwrap().san, "h3");
        assert_eq!(result.exercise.progress.right_first_try, 1);
        assert_eq!(trainer.next_exercise().unwrap(), None);
    }
}

#[test]
fn a_wrong_defence_shows_the_mate_and_is_taken_back() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let content = Content {
        exercises: &[ExerciseFile {
            motif: DEFEND,
            level: Level::Beginner,
            rows: BACK_RANK,
        }],
        ..Content::default()
    };
    let mut trainer = Trainer::with_content(environment(&database), content).unwrap();
    let start = trainer.start_exercises(Some(DEFEND)).unwrap().unwrap();
    for count in 1..=3 {
        let result = trainer.play_exercise_move("a7", "b7", 700).unwrap();
        let MoveOutcome::WrongMove { attempted, .. } = result.outcome else {
            panic!("{:?}", result.outcome);
        };
        assert_eq!(attempted.last_move.unwrap().san, "Rxb7");
        let mate = result.allowed_mate.unwrap();
        assert_eq!(mate.last_move.unwrap().san, "Rd1#");
        // The Wrong Move is still on the board, without the bishop.
        assert_eq!(mate.pieces.len(), start.position.pieces.len() - 1);

        let view = result.exercise;
        assert_eq!(view.position, start.position);
        assert_eq!(view.wrong_moves, count);
        assert_eq!(view.highlight.is_some(), count >= 2);
        let arrow = view.next_move.map(|next| next.san);
        assert_eq!(arrow.as_deref(), (count == 3).then_some("h3"));
    }
    trainer.play_exercise_move("h2", "h3", 1500).unwrap();
    let again = trainer.next_exercise().unwrap().unwrap();
    assert_eq!(again.progress.number, None);
    trainer.play_exercise_move("h2", "h3", 1500).unwrap();
    assert_eq!(trainer.next_exercise().unwrap(), None);

    let tries = stored(&database);
    assert_eq!(tries.len(), 1);
    assert_eq!(
        (tries[0].1.as_str(), tries[0].3, tries[0].4),
        ("defend-against-mate", false, 700)
    );
}

#[test]
fn the_mate_after_a_wrong_defence_can_be_any_promotion() {
    // White's own pieces shut the king in, so the pawn mates as a knight.
    let rows = "a,6k1/8/8/8/P7/7P/5pPK/6BR w - - 0 1,g1f2";
    let mut trainer = trainer_for(DEFEND, rows).unwrap();
    trainer.start_exercises(Some(DEFEND)).unwrap();
    let result = trainer.play_exercise_move("a4", "a5", 0).unwrap();
    let mate = result.allowed_mate.unwrap();
    assert_eq!(mate.last_move.unwrap().san, "f1=N#");
}

#[test]
fn a_wrong_defence_without_a_mate_is_only_taken_back() {
    // Kg1 stops the mate too, so no pack has this row.
    let rows = "a,3r3k/8/8/8/8/8/6PP/7K w - - 0 1,h2h3";
    let mut trainer = trainer_for(DEFEND, rows).unwrap();
    trainer.start_exercises(Some(DEFEND)).unwrap();
    let result = trainer.play_exercise_move("h1", "g1", 0).unwrap();
    assert!(matches!(result.outcome, MoveOutcome::WrongMove { .. }));
    assert_eq!(result.allowed_mate, None);
}

#[test]
fn only_a_wrong_defence_shows_a_mate() {
    // White mates with Rd8#. After h3, Black mates with Ra1#.
    let rows = "a,r5k1/5ppp/8/8/8/8/5PPP/3R2K1 b - - 0 1,a8a2 d1d8";
    let mut trainer = trainer_with(rows).unwrap();
    trainer.start_exercises(Some(MATE)).unwrap();
    let result = trainer.play_exercise_move("d1", "d2", 0).unwrap();
    assert!(matches!(result.outcome, MoveOutcome::WrongMove { .. }));
    assert_eq!(result.allowed_mate, None);
}

#[test]
fn defences_need_a_threat_that_the_one_move_stops() {
    let start = "3r4/Rb3ppk/8/8/7p/2P5/PP3PPP/7K w - - 0 1";
    for row in [
        // Does not stop the mate.
        format!("a,{start},a7b7"),
        // Goes on after the defence.
        format!("a,{start},h2h3 d8d1 h1h2"),
        // There is no threat.
        "a,8/Rb3ppk/8/8/7p/2P5/PP3PPP/7K w - - 0 1,h2h3".to_owned(),
        // The player is in check.
        "a,7k/8/8/8/8/8/6PP/3r3K w - - 0 1,h1g1".to_owned(),
    ] {
        assert!(trainer_for(DEFEND, &row).is_err(), "{row}");
    }
}

#[test]
fn a_tactic_is_solved_with_both_moves_and_is_stored() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let content = Content {
        exercises: &[ExerciseFile {
            motif: FORK,
            level: Level::Beginner,
            rows: KNIGHT_FORK,
        }],
        ..Content::default()
    };
    let mut trainer = Trainer::with_content(environment(&database), content).unwrap();
    let start = trainer.start_exercises(Some(FORK)).unwrap().unwrap();
    assert_eq!((start.motif, start.side), (Some(FORK), Side::White));
    assert_eq!((start.turn, start.moves_left), (Turn::Player, 2));
    assert_eq!(start.position.last_move.as_ref().unwrap().san, "Bc5");

    // This check does not win anything.
    let result = trainer.play_exercise_move("f1", "e1", 700).unwrap();
    assert!(matches!(result.outcome, MoveOutcome::WrongMove { .. }));
    assert_eq!(result.allowed_mate, None);
    assert_eq!(result.exercise.position, start.position);

    let result = trainer.play_exercise_move("d5", "c7", 900).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Correct);
    let replied = trainer.play_exercise_reply().unwrap();
    assert_eq!((replied.turn, replied.moves_left), (Turn::Player, 1));
    assert_eq!(replied.position.last_move.unwrap().san, "Kd7");
    let done = trainer.play_exercise_move("c7", "a8", 1500).unwrap();
    assert_eq!(done.outcome, MoveOutcome::Correct);
    assert_eq!(done.exercise.turn, Turn::Complete);

    let again = trainer.next_exercise().unwrap().unwrap();
    assert_eq!(again.progress.number, None);
    let tries = stored(&database);
    assert_eq!(tries.len(), 1);
    assert_eq!(
        (tries[0].1.as_str(), tries[0].3, tries[0].4),
        ("fork", false, 700)
    );
}

#[test]
fn an_exercise_goes_on_unless_it_ends_in_mate() {
    let solve = |motif, rows, moves: &[(&str, &str)]| {
        let mut trainer = trainer_for(motif, rows).unwrap();
        let start = trainer.start_exercises(Some(motif)).unwrap().unwrap();
        assert_eq!(start.play_on_from, None);
        let mut view = start;
        for (from, to) in moves {
            trainer.play_exercise_reply().unwrap();
            view = trainer.play_exercise_move(from, to, 0).unwrap().exercise;
        }
        assert_eq!(view.turn, Turn::Complete);
        view.play_on_from
    };
    let defended = "3r4/Rb3ppk/8/8/7p/2P4P/PP3PP1/7K b - - 0 1";
    let after = solve(DEFEND, BACK_RANK, &[("h2", "h3")]);
    assert_eq!(after.as_deref(), Some(defended));
    let fork = solve(FORK, KNIGHT_FORK, &[("d5", "c7"), ("c7", "a8")]);
    assert!(fork.is_some());
    let mate = solve(MATE_IN_TWO, TWO_ROOKS, &[("a1", "a7"), ("b6", "b8")]);
    assert_eq!(mate, None);
}

#[test]
fn a_mate_solves_a_tactic_too() {
    // The stored moves win a rook and a knight, but Qd8# is there. No pack has this row.
    let rows = "a,6k1/p4ppp/8/r6n/8/8/3Q4/3R2K1 b - - 0 1,a7a6 d2a5 g7g6 a5h5";
    let mut trainer = trainer_for(FORK, rows).unwrap();
    trainer.start_exercises(Some(FORK)).unwrap();
    let result = trainer.play_exercise_move("d2", "d8", 0).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Correct);
    assert_eq!(result.exercise.turn, Turn::Complete);
}

#[test]
fn a_tactic_needs_the_last_move_and_ends_with_taking_a_piece() {
    let start = "r3k3/pp3ppp/3b4/3N4/8/8/PP3PPP/5RK1 b - - 0 1";
    for moves in [
        // The opponent's last move is missing.
        "d5c7 e8d7 c7a8",
        "d6c5 d5c7",
        "d6c5 d5c7 e8d7",
        "d6c5 d5c7 e8d7 c7a8 a7a6",
        // Not legal: the king is in check.
        "d6c5 d5c7 a7a6 c7a8",
        // Takes nothing.
        "d6c5 d5c7 e8d7 c7b5",
        // Takes a pawn.
        "d6c5 d5f4 g7g6 f4g6",
    ] {
        let row = format!("a,{start},{moves}");
        for motif in Motif::ALL.into_iter().skip(3) {
            assert!(trainer_for(motif, &row).is_err(), "{moves}");
        }
    }
    assert!(trainer_for(MATE_IN_TWO, KNIGHT_FORK).is_err());
}

#[test]
fn tactics_are_mixed_with_mates_and_kept_secret() {
    let content = Content {
        exercises: &[
            ExerciseFile {
                motif: MATE_IN_TWO,
                level: Level::Beginner,
                rows: TWO_ROOKS,
            },
            ExerciseFile {
                motif: FORK,
                level: Level::Beginner,
                rows: KNIGHT_FORK,
            },
        ],
        ..Content::default()
    };
    let mut trainer = Trainer::with_content(environment(":memory:"), content).unwrap();
    let mut solve = |motif: Option<Motif>| {
        let mut solved = vec![];
        let mut next = trainer.start_exercises(motif).unwrap();
        while let Some(view) = next {
            assert_eq!(view.motif, motif);
            let is_fork = view.legal_moves.iter().any(|m| m.from == "d5");
            let moves = if is_fork {
                [("d5", "c7"), ("c7", "a8")]
            } else {
                [("a1", "a7"), ("b6", "b8")]
            };
            for (from, to) in moves {
                let result = trainer.play_exercise_move(from, to, 0).unwrap();
                assert_eq!(result.outcome, MoveOutcome::Correct);
                let view = trainer.play_exercise_reply().unwrap();
                if view.turn == Turn::Complete {
                    solved.push(view.motif.unwrap());
                } else {
                    assert_eq!(view.motif, motif);
                }
            }
            next = trainer.next_exercise().unwrap();
        }
        solved
    };
    assert_eq!(solve(Some(FORK)), [FORK]);
    assert_eq!(solve(Some(MATE_IN_TWO)), [MATE_IN_TWO]);
    let mixed = solve(None);
    assert_eq!(mixed.len(), 2);
    assert!(mixed.contains(&FORK) && mixed.contains(&MATE_IN_TWO));
}

#[test]
fn an_example_explains_every_move() {
    let examples = r#"
        [[examples]]
        motif = "mate-in-two"
        name = "Two rooks"
        fen = "8/5k2/1R6/8/8/8/8/R5K1 b - - 0 1"
        moves = "f7e7 a1a7 e7e8 b6b8"
        explanations = ["Check.", "Mate."]
    "#;
    let content = Content {
        examples: Some(examples),
        ..Content::default()
    };
    let error = Trainer::with_content(environment(":memory:"), content).err();
    let expected = "example Two rooks: must explain each of its steps";
    assert_eq!(
        error.map(|error| error.to_string()).as_deref(),
        Some(expected)
    );
}
