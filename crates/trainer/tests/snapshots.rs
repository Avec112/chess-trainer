mod common;

use std::{collections::HashSet, path::Path};

use common::{Calendar, SHIPPED_OPENINGS, environment, learn, opening, trainer, trainer_with};
use trainer::{
    Content, Environment, Mode, MoveOutcome, SessionView, SquareMove, Trainer, TrainerError, Turn,
};

const ITALIAN: &str = "italian-game";
const PHILIDOR: &str = "italian-philidor";
const POLERIO: &str = "italian-polerio";
const BERLIN: &str = "ruy-lopez-berlin";

/// The right move in a Snapshot, found by the position in the Opening's tree.
fn answer(trainer: &Trainer, view: &SessionView) -> SquareMove {
    let tree = &trainer.opening(&view.opening).unwrap().tree;
    let node = tree.iter().find(|node| node.position == view.position);
    let next = &tree[node.unwrap().children[0]].position;
    let next = next.last_move.as_ref().unwrap();
    SquareMove {
        from: next.from.clone(),
        to: next.to.clone(),
    }
}

fn play_right(trainer: &mut Trainer, view: &SessionView) -> SessionView {
    let SquareMove { from, to } = answer(trainer, view);
    let result = trainer.play_snapshot_move(&from, &to, 1500).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Correct);
    result.session
}

fn play_wrong(trainer: &mut Trainer, view: &SessionView) -> SessionView {
    let right = answer(trainer, view);
    let wrong = view.legal_moves.iter().find(|&m| *m != right).unwrap();
    let result = trainer
        .play_snapshot_move(&wrong.from, &wrong.to, 1500)
        .unwrap();
    assert!(matches!(result.outcome, MoveOutcome::WrongMove { .. }));
    result.session
}

/// Plays every Snapshot right, and returns how each looked at first.
fn play_all(trainer: &mut Trainer, opening: Option<&str>) -> Vec<SessionView> {
    let mut seen = vec![];
    let mut next = trainer.start_snapshots(opening).unwrap();
    while let Some(view) = next {
        play_right(trainer, &view);
        seen.push(view);
        next = trainer.next_snapshot().unwrap();
    }
    seen
}

/// What is stored about the tries, in order.
fn stored(database: &Path) -> Vec<(String, String, bool, u32)> {
    let database = rusqlite::Connection::open(database).unwrap();
    let mut query = database
        .prepare("SELECT opening_id, tried_on, is_right, millis FROM snapshot_try ORDER BY id")
        .unwrap();
    query
        .query_map((), |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn a_snapshot_is_one_move_in_the_middle_of_a_line() {
    let mut trainer = trainer();
    learn(&mut trainer, PHILIDOR);
    let view = trainer.start_snapshots(Some(ITALIAN)).unwrap().unwrap();

    assert_eq!((view.mode, view.turn), (Mode::Snapshot, Turn::Player));
    assert!(view.step >= trainer.opening(ITALIAN).unwrap().shows);
    assert_eq!((&view.line, &view.next_move), (&None, &None));
    assert!(view.position.last_move.is_some());

    let done = play_right(&mut trainer, &view);
    assert_eq!((done.turn, done.step), (Turn::Complete, view.step + 1));
    let played = done.position.last_move.unwrap();
    assert!(!played.explanation.is_empty());
}

#[test]
fn only_positions_the_player_has_learned_are_asked_and_each_once() {
    let file = opening(
        "white",
        &[
            ("a", "e4 e5 Nf3 Nc6 Bc4"),
            ("b", "e4 e5 Nf3 Nf6 Nxe5"),
            ("c", "e4 c5 Nf3"),
        ],
    );
    let mut trainer = trainer_with(&[&file]).unwrap();
    learn(&mut trainer, "a");
    learn(&mut trainer, "b");
    let seen = play_all(&mut trainer, Some("e4 e5 Nf3 Nc6 Bc4"));

    // After 1. e4 e5, 2...Nc6 and 2...Nf6, but not after 1...c5 or before 1. e4.
    let mut last_moves: Vec<_> = seen
        .iter()
        .map(|view| view.position.last_move.as_ref().unwrap().san.as_str())
        .collect();
    last_moves.sort_unstable();
    assert_eq!(last_moves, ["Nc6", "Nf6", "e5"]);
}

#[test]
fn a_line_that_is_learned_in_part_gives_no_later_positions() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    learn(&mut trainer, PHILIDOR);
    let all = play_all(&mut trainer, Some(ITALIAN)).len();
    rusqlite::Connection::open(&database)
        .unwrap()
        .execute("UPDATE learned_line SET learned_to = 7", ())
        .unwrap();
    let seen = play_all(&mut trainer, Some(ITALIAN));

    assert!(seen.len() < all, "{} of {all}", seen.len());
    assert!(!seen.is_empty());
    assert!(seen.iter().all(|view| view.step < 7));
}

#[test]
fn without_learned_lines_there_are_no_snapshots() {
    let mut trainer = trainer();
    assert_eq!(trainer.start_snapshots(Some(ITALIAN)).unwrap(), None);
    assert_eq!(trainer.start_snapshots(None).unwrap(), None);
    assert!(matches!(
        trainer.start_snapshots(Some("nope")),
        Err(TrainerError::UnknownOpening(_))
    ));
}

#[test]
fn every_shipped_line_has_snapshots() {
    let mut trainer = trainer();
    let lines: Vec<_> = trainer
        .openings()
        .unwrap()
        .iter()
        .flat_map(|summary| {
            let opening = trainer.opening(&summary.id).unwrap();
            let lines = opening.lines.iter();
            lines.map(|line| (opening.id.clone(), line.id.clone()))
        })
        .collect();
    for (opening, line) in lines {
        trainer.reset_progress().unwrap();
        learn(&mut trainer, &line);
        let started = trainer.start_snapshots(Some(&opening)).unwrap();
        assert!(started.is_some(), "{line}");
    }
}

#[test]
fn a_session_has_ten_different_positions_at_most() {
    let mut trainer = trainer();
    for line in trainer.opening(ITALIAN).unwrap().lines.clone() {
        learn(&mut trainer, &line.id);
    }
    let seen = play_all(&mut trainer, Some(ITALIAN));

    let numbers: Vec<_> = seen
        .iter()
        .map(|view| view.snapshot.as_ref().unwrap().number.unwrap())
        .collect();
    assert_eq!(numbers, (1..=10).collect::<Vec<_>>());
    let positions: HashSet<_> = seen.iter().map(|v| format!("{:?}", v.position)).collect();
    assert_eq!(positions.len(), 10);
}

#[test]
fn hints_come_as_in_practice() {
    let mut trainer = trainer();
    learn(&mut trainer, PHILIDOR);
    let view = trainer.start_snapshots(Some(ITALIAN)).unwrap().unwrap();
    let right = answer(&trainer, &view);

    let first = play_wrong(&mut trainer, &view);
    assert_eq!((first.highlight, first.next_move), (None, None));
    let second = play_wrong(&mut trainer, &view);
    assert_eq!(
        (second.highlight, second.next_move),
        (Some(right.from), None)
    );
    let third = play_wrong(&mut trainer, &view);
    assert_eq!(third.next_move.unwrap().to, right.to);
}

#[test]
fn a_missed_snapshot_returns_until_it_is_right_at_once() {
    let mut trainer = trainer();
    learn(&mut trainer, PHILIDOR);
    let missed = trainer.start_snapshots(Some(ITALIAN)).unwrap().unwrap();
    let total = missed.snapshot.as_ref().unwrap().total;
    play_wrong(&mut trainer, &missed);
    let stays = trainer.next_snapshot().unwrap().unwrap();
    assert_eq!(stays.position, missed.position, "the move is not found yet");
    play_right(&mut trainer, &missed);
    for _ in 1..total {
        let view = trainer.next_snapshot().unwrap().unwrap();
        play_right(&mut trainer, &view);
    }

    for is_wrong_again in [true, false] {
        let again = trainer.next_snapshot().unwrap().unwrap();
        assert_eq!(again.position, missed.position);
        assert_eq!(again.snapshot.as_ref().unwrap().number, None);
        if is_wrong_again {
            play_wrong(&mut trainer, &again);
        }
        let done = play_right(&mut trainer, &again).snapshot.unwrap();
        assert_eq!(done.left, usize::from(is_wrong_again));
        assert_eq!((done.right_first_try, done.total), (total - 1, total));
    }
    assert_eq!(trainer.next_snapshot().unwrap(), None);
}

#[test]
fn the_schedule_and_wrong_moves_of_lines_stay_the_same() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);
    let before = trainer.start_screen().unwrap();

    let view = trainer.start_snapshots(Some(ITALIAN)).unwrap().unwrap();
    play_wrong(&mut trainer, &view);
    let done = play_right(&mut trainer, &view);
    assert_eq!(done.returns_in_days, None);
    play_all(&mut trainer, Some(ITALIAN));

    assert_eq!(trainer.start_screen().unwrap(), before);
    assert_eq!(trainer.wrong_moves(PHILIDOR).unwrap(), 0);
}

#[test]
fn only_the_first_try_in_a_session_is_stored() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    learn(&mut trainer, PHILIDOR);

    let view = trainer.start_snapshots(Some(ITALIAN)).unwrap().unwrap();
    let illegal = trainer.play_snapshot_move("a1", "h8", 9).unwrap().outcome;
    assert_eq!(illegal, MoveOutcome::Illegal);
    play_wrong(&mut trainer, &view);
    play_wrong(&mut trainer, &view);
    play_right(&mut trainer, &view);
    let next = trainer.next_snapshot().unwrap().unwrap();
    play_right(&mut trainer, &next);
    // Leaving halfway keeps what is tried, and ends the round.
    trainer.start_practice(PHILIDOR).unwrap();
    assert_eq!(trainer.next_snapshot().unwrap(), None);

    let entry = |is_right| (ITALIAN.into(), "2026-01-30".into(), is_right, 1500);
    assert_eq!(stored(&database), [entry(false), entry(true)]);

    trainer.reset_progress().unwrap();
    assert_eq!(stored(&database), []);
}

#[test]
fn new_then_missed_then_oldest_snapshots_come_first() {
    // Eleven positions after the first move, so one is left out each time.
    let moves =
        "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d3 d6 O-O O-O Re1 a6 a4 Ba7 h3 h6 Nbd2 Re8 b4 Be6 Bxe6";
    let file = opening("white", &[("long", moves)]);
    let calendar = Calendar::starting_in_january();
    let content = Content {
        openings: &[&file],
        ..Content::default()
    };
    let mut trainer =
        Trainer::with_content(calendar.environment(Path::new(":memory:")), content).unwrap();
    learn(&mut trainer, "long");

    let steps = |seen: &[SessionView]| seen.iter().map(|v| v.step).collect::<HashSet<_>>();
    let all: HashSet<_> = (2..=22).step_by(2).collect();
    let first = steps(&play_all(&mut trainer, Some(moves)));
    assert_eq!(first.len(), 10);
    let left_out = *all.difference(&first).next().unwrap();

    // The new one is asked, and one of the others is missed.
    calendar.advance(1);
    let mut second = vec![];
    let mut missed = None;
    let mut next = trainer.start_snapshots(Some(moves)).unwrap();
    while let Some(view) = next {
        if missed.is_none() && view.step != left_out {
            play_wrong(&mut trainer, &view);
            missed = Some(view.step);
        }
        play_right(&mut trainer, &view);
        second.push(view);
        next = trainer.next_snapshot().unwrap();
    }
    assert!(steps(&second).contains(&left_out));
    let oldest = *all.difference(&steps(&second)).next().unwrap();

    calendar.advance(1);
    let third = steps(&play_all(&mut trainer, Some(moves)));
    assert!(third.contains(&missed.unwrap()));
    assert!(third.contains(&oldest));
}

#[test]
fn the_seed_decides_the_order() {
    let order = |seed| {
        let environment = Environment {
            seed,
            ..environment(":memory:")
        };
        let content = Content {
            openings: SHIPPED_OPENINGS,
            ..Content::default()
        };
        let mut trainer = Trainer::with_content(environment, content).unwrap();
        learn(&mut trainer, POLERIO);
        learn(&mut trainer, BERLIN);
        let seen = play_all(&mut trainer, None);
        seen.iter().map(|view| view.step).collect::<Vec<_>>()
    };
    assert_eq!(order(1), order(1));
    assert_ne!(order(1), order(2));
}

#[test]
fn mixed_snapshots_need_two_openings_and_hide_which_it_is() {
    let mut trainer = trainer();
    learn(&mut trainer, PHILIDOR);
    learn(&mut trainer, POLERIO);
    assert!(!trainer.start_screen().unwrap().mixed_snapshots);
    learn(&mut trainer, BERLIN);
    assert!(trainer.start_screen().unwrap().mixed_snapshots);

    let view = trainer.start_snapshots(None).unwrap().unwrap();
    assert!(view.snapshot.as_ref().unwrap().opening_is_secret);
    let done = play_right(&mut trainer, &view);
    assert!(!done.snapshot.unwrap().opening_is_secret);

    let openings: HashSet<_> = play_all(&mut trainer, None)
        .into_iter()
        .map(|view| view.opening)
        .collect();
    assert_eq!(openings.len(), 2);

    let named = trainer.start_snapshots(Some(ITALIAN)).unwrap().unwrap();
    assert!(!named.snapshot.unwrap().opening_is_secret);
}

#[test]
fn a_position_with_two_answers_is_only_asked_within_an_opening() {
    let italian = opening("white", &[("italian", "e4 e5 Nf3 Nc6 Bc4")]);
    let spanish = opening("white", &[("spanish", "e4 e5 Nf3 Nc6 Bb5")]);
    let mut trainer = trainer_with(&[&italian, &spanish]).unwrap();
    learn(&mut trainer, "italian");
    let after_nc6 = |seen: &[SessionView]| seen.iter().filter(|view| view.step == 4).count();
    assert_eq!(after_nc6(&play_all(&mut trainer, None)), 1);

    learn(&mut trainer, "spanish");
    let mixed = play_all(&mut trainer, None);
    assert_eq!((mixed.len(), after_nc6(&mixed)), (1, 0), "2. Nf3 is shared");
    let own = play_all(&mut trainer, Some("e4 e5 Nf3 Nc6 Bb5"));
    assert_eq!(after_nc6(&own), 1);
}

/// The main number must not count what Practice made the player remember.
#[test]
fn a_try_knows_when_a_line_through_the_position_was_last_seen() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let file = opening(
        "white",
        &[("a", "e4 e5 Nf3 Nc6 Bc4"), ("b", "e4 e5 Nf3 Nf6 Nxe5")],
    );
    let content = Content {
        openings: &[&file],
        ..Content::default()
    };
    let mut trainer = Trainer::with_content(calendar.environment(&database), content).unwrap();
    learn(&mut trainer, "a");
    learn(&mut trainer, "b");
    let seen = |database: &Path| {
        let database = rusqlite::Connection::open(database).unwrap();
        let mut query = database
            .prepare("SELECT position, lines_seen_on FROM snapshot_try ORDER BY id DESC LIMIT 3")
            .unwrap();
        let mut days: Vec<(String, Option<String>)> = query
            .query_map((), |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        days.sort();
        days.into_iter().map(|(_, day)| day).collect::<Vec<_>>()
    };
    let day = |day: &str| Some(day.to_owned());

    // Snapshots do not count, and starting Practice is enough.
    calendar.advance(1);
    play_all(&mut trainer, Some("e4 e5 Nf3 Nc6 Bc4"));
    assert_eq!(seen(&database), vec![day("2026-01-30"); 3]);
    trainer.start_practice("b").unwrap();
    calendar.advance(1);
    play_all(&mut trainer, Some("e4 e5 Nf3 Nc6 Bc4"));
    let mut days = seen(&database);
    days.sort();
    let (old, new) = (day("2026-01-30"), day("2026-01-31"));
    assert_eq!(days, [old, new.clone(), new], "2. Nf3 is in both lines");

    // From before the days were stored.
    rusqlite::Connection::open(&database)
        .unwrap()
        .execute("UPDATE learned_line SET seen_on = NULL", ())
        .unwrap();
    play_all(&mut trainer, Some("e4 e5 Nf3 Nc6 Bc4"));
    assert_eq!(seen(&database), [None, None, None]);
}

#[test]
fn a_reset_that_fails_does_not_hold_back_what_is_saved_later() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    learn(&mut trainer, PHILIDOR);
    let other = rusqlite::Connection::open(&database).unwrap();
    other
        .execute_batch(
            "CREATE TRIGGER no BEFORE DELETE ON learned_line
             BEGIN SELECT RAISE(ABORT, 'no'); END",
        )
        .unwrap();
    assert!(trainer.reset_progress().is_err());
    trainer.set_sound_on(false).unwrap();
    drop(trainer);

    let trainer = Trainer::open(environment(&database)).unwrap();
    assert!(!trainer.sound_on().unwrap());
    assert_eq!(trainer.learned_lines().unwrap(), [PHILIDOR]);
}
