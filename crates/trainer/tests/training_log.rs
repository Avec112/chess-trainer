mod common;

use std::path::Path;

use common::{Calendar, back_to_0_6_0, follow_arrow, learn, play_from_memory};
use trainer::{MoveOutcome, Trainer, Turn};

const PHILIDOR: &str = "italian-philidor";
const POLERIO: &str = "italian-polerio";

/// A row in the log: the Line, the day, the mode, whether it returned in the
/// same session, the Wrong Moves and the time.
type Row = (String, String, String, bool, u32, u32);

fn log(database: &Path) -> Vec<Row> {
    let database = rusqlite::Connection::open(database).unwrap();
    let mut query = database
        .prepare(
            "SELECT line_id, completed_on, mode, is_retry, wrong_moves, millis
             FROM line_try ORDER BY id",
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
                row.get(5)?,
            ))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

fn began_on(database: &Path) -> Option<String> {
    rusqlite::Connection::open(database)
        .unwrap()
        .query_row("SELECT began_on FROM settings", (), |row| row.get(0))
        .unwrap()
}

fn row(line: &str, day: &str, mode: &str, is_retry: bool, wrong_moves: u32) -> Row {
    (
        line.into(),
        day.into(),
        mode.into(),
        is_retry,
        wrong_moves,
        0,
    )
}

/// Plays a move that is not in the Line, from the starting position.
fn play_wrong(trainer: &mut Trainer) {
    let result = trainer.play_move("a2", "a3").unwrap();
    assert!(matches!(result.outcome, MoveOutcome::WrongMove { .. }));
}

#[test]
fn each_completed_line_is_logged() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);
    let view = trainer.start_practice(PHILIDOR).unwrap();
    play_wrong(&mut trainer);
    play_from_memory(&mut trainer, view);

    assert_eq!(
        log(&database),
        [
            row(PHILIDOR, "2026-01-30", "learn", false, 0),
            row(PHILIDOR, "2026-01-31", "practice", false, 1),
        ]
    );
}

#[test]
fn a_line_that_is_broken_off_is_not_logged() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Calendar::starting_in_january().open(&database);
    let view = trainer.start_learning(PHILIDOR).unwrap();
    follow_arrow(&mut trainer, &view);
    learn(&mut trainer, POLERIO);
    // Nothing more can be played in a Line that is complete.
    trainer.play_move("a2", "a3").unwrap();

    assert_eq!(
        log(&database),
        [row(POLERIO, "2026-01-30", "learn", false, 0)]
    );
}

#[test]
fn a_line_that_returns_in_the_same_session_has_a_row_of_its_own() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    learn(&mut trainer, PHILIDOR);
    calendar.advance(1);
    let view = trainer.start_due_practice().unwrap().unwrap();
    play_wrong(&mut trainer);
    play_from_memory(&mut trainer, view);
    let view = trainer.next_due_line().unwrap().unwrap();
    play_from_memory(&mut trainer, view);

    assert_eq!(
        log(&database)[1..],
        [
            row(PHILIDOR, "2026-01-31", "practice", false, 1),
            row(PHILIDOR, "2026-01-31", "practice", true, 0),
        ]
    );
}

/// The time logged when `minutes` pass before each of the first moves.
fn millis_with_pauses(minutes: &[i64]) -> u32 {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    let mut minutes = minutes.iter();
    let mut view = trainer.start_learning(PHILIDOR).unwrap();
    while view.turn != Turn::Complete {
        calendar.advance_minutes(*minutes.next().unwrap_or(&0));
        view = follow_arrow(&mut trainer, &view);
    }
    log(&database)[0].5
}

#[test]
fn the_time_between_moves_is_added_up_with_at_most_two_minutes_for_each() {
    const MINUTE: u32 = 60_000;
    assert_eq!(millis_with_pauses(&[1, 1, 1]), 3 * MINUTE);
    assert_eq!(millis_with_pauses(&[1, 600, 1]), 4 * MINUTE);
    // The clock may be set back.
    assert_eq!(millis_with_pauses(&[1, -600, 1]), 2 * MINUTE);
}

#[test]
fn a_new_player_begins_the_day_the_app_is_first_opened() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    drop(calendar.open(&database));
    calendar.advance(1);
    drop(calendar.open(&database));

    assert_eq!(began_on(&database).as_deref(), Some("2026-01-30"));
}

/// Takes the database back to how it was before the log, and runs `change`.
fn before_the_log(database: &Path, change: &str) {
    let connection = rusqlite::Connection::open(database).unwrap();
    back_to_0_6_0(&connection);
    connection
        .execute_batch(&format!(
            "DROP TABLE line_try;
             ALTER TABLE settings DROP COLUMN began_on;
             {change};
             PRAGMA user_version = 27;"
        ))
        .unwrap();
}

#[test]
fn a_player_from_before_the_log_began_with_the_first_they_trained() {
    for (change, expected) in [
        ("", "2026-01-30"),
        (
            "INSERT INTO snapshot_try (opening_id, position, tried_on, is_right, millis)
             VALUES ('italian-game', '', '2026-01-20', 1, 0)",
            "2026-01-20",
        ),
        (
            "INSERT INTO exercise_try (exercise_id, motif, tried_on, is_right, millis)
             VALUES ('a', 'fork', '2026-01-10', 1, 0)",
            "2026-01-10",
        ),
        ("DELETE FROM learned_line", "2026-02-09"),
    ] {
        let folder = tempfile::tempdir().unwrap();
        let database = folder.path().join("progress.sqlite");
        let calendar = Calendar::starting_in_january();
        learn(&mut calendar.open(&database), PHILIDOR);
        before_the_log(&database, change);
        calendar.advance(10);
        let trainer = calendar.open(&database);

        assert_eq!(began_on(&database).as_deref(), Some(expected), "{change}");
        assert_eq!(log(&database), []);
        let is_learned = trainer.learned_lines().unwrap() == [PHILIDOR];
        assert_eq!(is_learned, !change.starts_with("DELETE"));
    }
}

#[test]
fn reset_progress_empties_the_log_and_begins_again() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    learn(&mut trainer, PHILIDOR);
    calendar.advance(5);
    trainer.reset_progress().unwrap();

    assert_eq!(log(&database), []);
    assert_eq!(began_on(&database).as_deref(), Some("2026-02-04"));
}
