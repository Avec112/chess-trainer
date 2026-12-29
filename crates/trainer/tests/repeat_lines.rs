mod common;

use std::path::Path;

use common::{Calendar, learn, play_from_memory};
use trainer::{Amount, Mode, SessionView, Trainer, Turn};

const PHILIDOR: &str = "italian-philidor";

fn start() -> (Calendar, Trainer) {
    let calendar = Calendar::starting_in_january();
    let trainer = calendar.open(Path::new(":memory:"));
    (calendar, trainer)
}

/// Practises one Line without Wrong Moves and returns the last view.
fn practise(trainer: &mut Trainer, line: &str) -> SessionView {
    let started = trainer.start_practice(line).unwrap();
    play_from_memory(trainer, started).pop().unwrap()
}

/// Practises one Line with a Wrong Move at the start.
fn practise_with_wrong_move(trainer: &mut Trainer, line: &str) -> SessionView {
    trainer.start_practice(line).unwrap();
    let view = trainer.play_move("a2", "a3").unwrap().session;
    play_from_memory(trainer, view).pop().unwrap()
}

#[test]
fn a_newly_learned_line_is_due_the_next_day() {
    let (calendar, mut trainer) = start();
    let view = learn(&mut trainer, PHILIDOR);

    assert_eq!(view.returns_in_days, Some(1));
    assert!(trainer.due_lines().unwrap().is_empty());
    calendar.advance(1);
    assert_eq!(trainer.due_lines().unwrap(), [PHILIDOR]);
}

#[test]
fn the_register_counts_due_lines_per_opening() {
    let (_, trainer) = start_with_due_lines();
    let openings = trainer.openings().unwrap();
    let due = |id: &str| openings.iter().find(|o| o.id == id).unwrap().due_lines;

    assert_eq!((due("italian-game"), due("queens-gambit")), (1, 0));
}

#[test]
fn flawless_practice_of_a_due_line_grows_the_interval_up_to_30_days() {
    let (calendar, mut trainer) = start();
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);

    for days in [3, 7, 14, 30, 30, 30] {
        assert_eq!(practise(&mut trainer, PHILIDOR).returns_in_days, Some(days));
        calendar.advance(days - 1);
        assert!(trainer.due_lines().unwrap().is_empty(), "after {days} - 1");
        calendar.advance(1);
        assert_eq!(trainer.due_lines().unwrap(), [PHILIDOR], "after {days}");
    }
}

#[test]
fn a_line_stays_due_until_it_is_practised_and_counts_from_that_day() {
    let (calendar, mut trainer) = start();
    learn(&mut trainer, PHILIDOR);
    calendar.advance(10);

    assert_eq!(trainer.due_lines().unwrap(), [PHILIDOR]);
    assert_eq!(practise(&mut trainer, PHILIDOR).returns_in_days, Some(3));
}

#[test]
fn a_wrong_move_resets_a_due_line_and_the_retry_does_not_advance_it() {
    let (calendar, mut trainer) = start();
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);
    practise(&mut trainer, PHILIDOR);
    calendar.advance(3);

    let view = practise_with_wrong_move(&mut trainer, PHILIDOR);
    assert_eq!(view.returns_in_days, Some(1));
    assert_eq!(practise(&mut trainer, PHILIDOR).returns_in_days, Some(1));

    calendar.advance(1);
    assert_eq!(practise(&mut trainer, PHILIDOR).returns_in_days, Some(3));
}

#[test]
fn free_practice_changes_the_schedule_only_after_a_wrong_move() {
    let (calendar, mut trainer) = start();
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);
    practise(&mut trainer, PHILIDOR);
    calendar.advance(3);
    practise(&mut trainer, PHILIDOR);

    calendar.advance(2);
    assert_eq!(practise(&mut trainer, PHILIDOR).returns_in_days, Some(5));
    let view = practise_with_wrong_move(&mut trainer, PHILIDOR);
    assert_eq!(view.returns_in_days, Some(1));
}

#[test]
fn a_wrong_move_resets_the_line_even_if_the_player_leaves() {
    let (calendar, mut trainer) = start();
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);
    practise(&mut trainer, PHILIDOR);

    trainer.start_practice(PHILIDOR).unwrap();
    trainer.play_move("a2", "a3").unwrap();
    calendar.advance(1);
    assert_eq!(trainer.due_lines().unwrap(), [PHILIDOR]);
}

#[test]
fn learning_a_line_again_leaves_its_schedule_unchanged() {
    let (calendar, mut trainer) = start();
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);
    practise(&mut trainer, PHILIDOR);

    assert_eq!(learn(&mut trainer, PHILIDOR).returns_in_days, Some(3));
}

#[test]
fn the_schedule_survives_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut first = calendar.open(&database);
    learn(&mut first, PHILIDOR);
    calendar.advance(1);
    practise(&mut first, PHILIDOR);
    drop(first);

    let mut second = calendar.open(&database);
    calendar.advance(2);
    assert!(second.due_lines().unwrap().is_empty());
    calendar.advance(1);
    assert_eq!(second.due_lines().unwrap(), [PHILIDOR]);
    assert_eq!(practise(&mut second, PHILIDOR).returns_in_days, Some(7));
}

#[test]
fn progress_from_before_the_schedule_existed_is_kept() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    // The database as the version before this one left it.
    let old = rusqlite::Connection::open(&database).unwrap();
    old.execute_batch(
        "CREATE TABLE learned_line (
            line_id TEXT PRIMARY KEY,
            learned_on TEXT NOT NULL
        ) STRICT;
        ALTER TABLE learned_line ADD COLUMN wrong_moves INTEGER NOT NULL DEFAULT 0;
        INSERT INTO learned_line VALUES ('italian-philidor', '2026-01-30', 4);
        PRAGMA user_version = 2;",
    )
    .unwrap();
    drop(old);

    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    assert_eq!(trainer.learned_lines().unwrap(), [PHILIDOR]);
    assert_eq!(trainer.wrong_moves(PHILIDOR).unwrap(), 4);
    assert!(trainer.due_lines().unwrap().is_empty());
    calendar.advance(1);
    assert_eq!(trainer.due_lines().unwrap(), [PHILIDOR]);
    assert_eq!(practise(&mut trainer, PHILIDOR).returns_in_days, Some(3));
}

const RUY: &str = "ruy-lopez-berlin";
const CARO: &str = "caro-kann-advance";

/// A Trainer where three Lines, for both Sides, are Due.
fn start_with_due_lines() -> (Calendar, Trainer) {
    let (calendar, mut trainer) = start();
    for line in [PHILIDOR, RUY, CARO] {
        learn(&mut trainer, line);
    }
    calendar.advance(1);
    (calendar, trainer)
}

/// Plays a Wrong Move for either Side at the start of a Line.
fn play_wrong_move(trainer: &mut Trainer, started: SessionView) -> SessionView {
    if started.turn == Turn::Player {
        return trainer.play_move("a2", "a3").unwrap().session;
    }
    trainer.play_opponent_move().unwrap();
    let view = trainer.play_move("a7", "a6").unwrap().session;
    assert_eq!(view.wrong_moves, 1);
    view
}

#[test]
fn one_session_goes_through_all_due_lines() {
    let (_, mut trainer) = start_with_due_lines();
    learn(&mut trainer, "italian-polerio");

    let mut next = trainer.start_due_practice().unwrap();
    let mut practised = vec![];
    for left in [2, 1, 0] {
        let started = next.unwrap();
        assert_eq!((started.mode, &started.line), (Mode::Practice, &None));
        let last = play_from_memory(&mut trainer, started).pop().unwrap();
        assert_eq!(last.due_lines_left, Some(left));
        practised.push(last.line.unwrap());
        next = trainer.next_due_line().unwrap();
    }

    assert_eq!(next, None);
    practised.sort();
    assert_eq!(practised, [CARO, PHILIDOR, RUY]);
    assert!(trainer.due_lines().unwrap().is_empty());
}

#[test]
fn a_line_with_a_wrong_move_returns_last_until_it_is_flawless() {
    let (calendar, mut trainer) = start_with_due_lines();
    // Give the Lines a longer interval, to see it being reset.
    for line in [PHILIDOR, RUY, CARO] {
        practise(&mut trainer, line);
    }
    calendar.advance(3);

    let started = trainer.start_due_practice().unwrap().unwrap();
    let opening = started.opening.clone();
    play_wrong_move(&mut trainer, started);
    let last = finish_line(&mut trainer);
    let wrong_line = last.line.unwrap();
    assert_eq!(last.due_lines_left, Some(3), "it comes back");
    assert_eq!(last.due_lines_to_repeat, 1, "two others are left");

    for _ in 0..2 {
        let started = trainer.next_due_line().unwrap().unwrap();
        assert_ne!(started.opening, opening);
        play_from_memory(&mut trainer, started);
    }
    // Wrong again, so it returns once more.
    let started = trainer.next_due_line().unwrap().unwrap();
    assert_eq!(started.opening, opening);
    play_wrong_move(&mut trainer, started);
    assert_eq!(finish_line(&mut trainer).due_lines_left, Some(1));

    let started = trainer.next_due_line().unwrap().unwrap();
    let last = play_from_memory(&mut trainer, started).pop().unwrap();
    assert_eq!(last.line, Some(wrong_line));
    assert_eq!(
        (last.due_lines_left, last.due_lines_to_repeat),
        (Some(0), 0)
    );
    assert_eq!(last.returns_in_days, Some(1), "the retry does not advance");
    assert_eq!(trainer.next_due_line().unwrap(), None);
}

/// Finishes the Line by following the arrows, which takes Wrong Moves to get.
fn finish_line(trainer: &mut Trainer) -> SessionView {
    loop {
        let view = trainer.play_opponent_move().unwrap();
        if view.turn == Turn::Complete {
            return view;
        }
        let mut hint = view.next_move;
        // Moving a rook's pawn back and forth is never right in these Lines.
        while hint.is_none() {
            let wrong = view
                .legal_moves
                .iter()
                .find(|m| m.from.starts_with('h') && m.to.starts_with('h'))
                .unwrap();
            hint = trainer
                .play_move(&wrong.from, &wrong.to)
                .unwrap()
                .session
                .next_move;
        }
        let next = hint.unwrap();
        let played = trainer.play_move(&next.from, &next.to).unwrap();
        if played.session.turn == Turn::Complete {
            return played.session;
        }
    }
}

#[test]
fn there_is_no_session_when_nothing_is_due() {
    let (_, mut trainer) = start();
    assert_eq!(trainer.start_due_practice().unwrap(), None);
    learn(&mut trainer, PHILIDOR);
    assert_eq!(trainer.start_due_practice().unwrap(), None);
}

#[test]
fn asking_for_the_next_line_early_keeps_the_current_one() {
    let (_, mut trainer) = start_with_due_lines();
    let started = trainer.start_due_practice().unwrap();
    assert_eq!(trainer.next_due_line().unwrap(), started);
}

#[test]
fn other_practice_is_not_part_of_the_due_session() {
    let (_, mut trainer) = start_with_due_lines();
    trainer.start_due_practice().unwrap();
    let view = practise(&mut trainer, PHILIDOR);

    assert_eq!(view.due_lines_left, None);
    assert_eq!(trainer.next_due_line().unwrap(), None);
}

#[test]
fn the_start_screen_suggests_a_first_line_to_a_new_player() {
    let (_, trainer) = start();
    let screen = trainer.start_screen().unwrap();

    assert_eq!((screen.due_lines, screen.learned_lines), (0, 0));
    assert_eq!(screen.next_due_in_days, None);
    let suggestion = screen.line_to_learn.unwrap();
    assert_eq!(suggestion.opening, "italian-game");
    assert_eq!(suggestion.line, "italian-fried-liver");
    assert_eq!(suggestion.name, "Fried Liver Attack");
}

#[test]
fn the_start_screen_counts_due_lines_or_tells_when_the_next_one_is() {
    let (calendar, mut trainer) = start_with_due_lines();
    assert_eq!(trainer.start_screen().unwrap().due_lines, 3);

    for line in [PHILIDOR, RUY, CARO] {
        practise(&mut trainer, line);
    }
    calendar.advance(1);
    let screen = trainer.start_screen().unwrap();
    assert_eq!((screen.due_lines, screen.learned_lines), (0, 3));
    assert_eq!(screen.next_due_in_days, Some(2));
}

#[test]
fn nothing_is_suggested_when_every_line_is_learned() {
    learn_all_suggested(Amount::Everything);
}

#[test]
fn nothing_is_suggested_when_the_lines_of_a_small_amount_are_learned() {
    learn_all_suggested(Amount::ALittle);
}

fn learn_all_suggested(amount: Amount) {
    let (_, mut trainer) = start();
    trainer.set_amount(amount).unwrap();
    // More rounds than there are Lines, so a Line that comes back is noticed.
    for _ in 0..2000 {
        let Some(suggestion) = trainer.start_screen().unwrap().line_to_learn else {
            break;
        };
        learn(&mut trainer, &suggestion.line);
    }
    assert_eq!(trainer.start_screen().unwrap().line_to_learn, None);
    for opening in trainer.openings().unwrap() {
        // The app suggests only some of the Lines when asked for a little.
        let suggested = match (amount, opening.id.as_str()) {
            // Five in all, since they share a place in the course.
            (Amount::ALittle, "italian-game") => 4,
            (Amount::ALittle, "e4-other-replies") => 1,
            (Amount::ALittle, _) => opening.lines.min(5),
            _ => opening.lines,
        };
        assert_eq!(opening.learned_lines, suggested, "{}", opening.id);
    }
}

#[test]
fn a_retry_after_midnight_does_not_advance_the_line() {
    let (calendar, mut trainer) = start();
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);

    let started = trainer.start_due_practice().unwrap().unwrap();
    play_wrong_move(&mut trainer, started);
    let last = finish_line(&mut trainer);
    assert!(last.returns_this_session);
    calendar.advance(1);
    let retry = trainer.next_due_line().unwrap().unwrap();
    let last = play_from_memory(&mut trainer, retry).pop().unwrap();

    assert!(!last.returns_this_session);
    assert_eq!(last.returns_in_days, Some(0), "due today, as promised");
    assert_eq!(trainer.due_lines().unwrap(), [PHILIDOR]);
    assert_eq!(practise(&mut trainer, PHILIDOR).returns_in_days, Some(3));
}

#[test]
fn a_line_completed_after_midnight_counts_from_the_new_day() {
    let (calendar, mut trainer) = start();
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);
    let started = trainer.start_practice(PHILIDOR).unwrap();
    calendar.advance(1);
    let last = play_from_memory(&mut trainer, started).pop().unwrap();

    assert_eq!(last.returns_in_days, Some(3));
    calendar.advance(2);
    assert!(trainer.due_lines().unwrap().is_empty());
}

#[test]
fn leaving_the_due_session_after_a_wrong_move_leaves_that_line_for_tomorrow() {
    let (calendar, mut trainer) = start_with_due_lines();
    let started = trainer.start_due_practice().unwrap().unwrap();
    play_wrong_move(&mut trainer, started);

    let started = trainer.start_due_practice().unwrap().unwrap();
    assert_eq!(started.due_lines_left, Some(1));
    calendar.advance(1);
    assert_eq!(trainer.due_lines().unwrap().len(), 3);
}

#[test]
fn a_reset_survives_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut first = calendar.open(&database);
    learn(&mut first, PHILIDOR);
    calendar.advance(1);
    practise(&mut first, PHILIDOR);
    practise_with_wrong_move(&mut first, PHILIDOR);
    drop(first);

    let mut second = calendar.open(&database);
    calendar.advance(1);
    assert_eq!(second.due_lines().unwrap(), [PHILIDOR]);
    assert_eq!(practise(&mut second, PHILIDOR).returns_in_days, Some(3));
}
