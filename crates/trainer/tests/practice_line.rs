mod common;

use common::{environment, learn, trainer, trainer_with_whole_lines};
use trainer::{Amount, Mode, MoveOutcome, SessionView, Trainer, TrainerError, Turn};

const PHILIDOR: &str = "italian-philidor";

/// A Trainer where the Philidor Defense is a Learned Line.
fn trainer_with_learned_line() -> Trainer {
    let mut trainer = trainer_with_whole_lines();
    learn(&mut trainer, PHILIDOR);
    trainer
}

#[test]
fn practice_starts_without_giving_the_move_away() {
    let mut trainer = trainer_with_learned_line();
    let view = trainer.start_practice(PHILIDOR).unwrap();

    assert_eq!(view.mode, Mode::Practice);
    assert_eq!(view.turn, Turn::Player);
    assert_eq!(view.step, 0);
    assert_eq!(view.next_move, None);
    assert_eq!(view.legal_moves.len(), 20);
}

#[test]
fn practising_a_line_that_is_not_learned_starts_learn_instead() {
    let mut trainer = trainer();
    let view = trainer.start_practice(PHILIDOR).unwrap();

    assert_eq!(view.mode, Mode::Learn);
    assert_eq!(view.next_move.unwrap().san, "e4");
}

/// The player's moves in the Philidor Defense.
const PLAYER_MOVES: [(&str, &str); 7] = [
    ("e2", "e4"),
    ("g1", "f3"),
    ("d2", "d4"),
    ("f3", "d4"),
    ("b1", "c3"),
    ("f1", "e2"),
    ("e1", "g1"),
];

/// Plays the player's moves from `from_move` to the end, and the replies between them.
fn finish(trainer: &mut Trainer, from_move: usize) -> SessionView {
    let mut last = None;
    for (from, to) in &PLAYER_MOVES[from_move..] {
        let played = trainer.play_move(from, to).unwrap();
        assert_eq!(played.outcome, MoveOutcome::Correct, "{from}-{to}");
        last = Some(played.session);
        trainer.play_opponent_move().unwrap();
    }
    last.unwrap()
}

#[test]
fn playing_the_line_from_memory_completes_it_without_wrong_moves() {
    let mut trainer = trainer_with_learned_line();
    trainer.start_practice(PHILIDOR).unwrap();
    let view = finish(&mut trainer, 0);

    assert_eq!(view.turn, Turn::Complete);
    assert_eq!(view.wrong_moves, 0);
    assert_eq!(view.next_line, None);
}

#[test]
fn the_opponents_coming_move_is_not_shown() {
    let mut trainer = trainer_with_learned_line();
    trainer.start_practice(PHILIDOR).unwrap();
    let view = trainer.play_move("e2", "e4").unwrap().session;

    assert_eq!(view.turn, Turn::Opponent);
    assert_eq!(view.next_move, None);
    let view = trainer.play_opponent_move().unwrap();
    assert_eq!(view.position.last_move.unwrap().san, "e5");
    assert_eq!(view.next_move, None);
}

#[test]
fn a_wrong_move_is_shown_counted_and_taken_back() {
    let mut trainer = trainer_with_learned_line();
    let before = trainer.start_practice(PHILIDOR).unwrap();
    let played = trainer.play_move("d2", "d4").unwrap();

    let MoveOutcome::WrongMove { attempted, .. } = played.outcome else {
        panic!("expected a wrong move");
    };
    assert_eq!(attempted.last_move.unwrap().san, "d4");
    assert_eq!(played.session.position, before.position);
    assert_eq!(played.session.turn, Turn::Player);
    assert_eq!(played.session.wrong_moves, 1);
    assert_eq!(finish(&mut trainer, 0).wrong_moves, 1);
}

/// Plays a legal move that is wrong in every position before the third move.
fn play_wrong_move(trainer: &mut Trainer) -> SessionView {
    let played = trainer.play_move("a2", "a3").unwrap();
    assert!(matches!(played.outcome, MoveOutcome::WrongMove { .. }));
    played.session
}

#[test]
fn hints_grow_with_each_wrong_move_in_a_position() {
    let mut trainer = trainer_with_learned_line();
    trainer.start_practice(PHILIDOR).unwrap();

    let first = play_wrong_move(&mut trainer);
    assert_eq!((first.highlight, first.next_move), (None, None));

    let second = play_wrong_move(&mut trainer);
    assert_eq!(second.highlight.as_deref(), Some("e2"));
    assert_eq!(second.next_move, None);

    for _ in 3..=4 {
        let view = play_wrong_move(&mut trainer);
        let next = view.next_move.unwrap();
        assert_eq!((next.from.as_str(), next.to.as_str()), ("e2", "e4"));
        assert_eq!(view.turn, Turn::Player, "the player still plays the move");
        assert_eq!(view.step, 0);
    }
    assert_eq!(finish(&mut trainer, 0).wrong_moves, 4);
}

#[test]
fn hints_start_over_in_the_next_position() {
    let mut trainer = trainer_with_learned_line();
    trainer.start_practice(PHILIDOR).unwrap();
    for _ in 0..3 {
        play_wrong_move(&mut trainer);
    }

    let view = trainer.play_move("e2", "e4").unwrap().session;
    assert_eq!((view.highlight, view.next_move), (None, None));
    let view = trainer.play_opponent_move().unwrap();
    assert_eq!((view.highlight, view.next_move), (None, None));

    let view = play_wrong_move(&mut trainer);
    assert_eq!((view.highlight, view.next_move), (None, None));
    let view = play_wrong_move(&mut trainer);
    assert_eq!(view.highlight.as_deref(), Some("g1"));
    assert_eq!(view.wrong_moves, 5);
}

#[test]
fn illegal_moves_are_never_counted() {
    let mut trainer = trainer_with_learned_line();
    let before = trainer.start_practice(PHILIDOR).unwrap();

    for (from, to) in [("e2", "e5"), ("e7", "e5"), ("e4", "e5"), ("nonsense", "e4")] {
        let played = trainer.play_move(from, to).unwrap();
        assert_eq!(played.outcome, MoveOutcome::Illegal, "{from}-{to}");
        assert_eq!(played.session, before);
    }
}

#[test]
fn wrong_moves_are_remembered_per_line_across_sessions_and_restarts() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut first = Trainer::open(environment(&database)).unwrap();
    first.set_amount(Amount::Everything).unwrap();
    learn(&mut first, PHILIDOR);
    learn(&mut first, "italian-polerio");
    assert_eq!(first.wrong_moves(PHILIDOR).unwrap(), 0);

    first.start_practice(PHILIDOR).unwrap();
    play_wrong_move(&mut first);
    finish(&mut first, 0);
    // Leaving before the end does not undo a wrong move.
    first.start_practice(PHILIDOR).unwrap();
    play_wrong_move(&mut first);
    drop(first);

    let mut second = Trainer::open(environment(&database)).unwrap();
    assert_eq!(second.wrong_moves(PHILIDOR).unwrap(), 2);
    assert_eq!(second.wrong_moves("italian-polerio").unwrap(), 0);
    learn(&mut second, PHILIDOR);
    assert_eq!(second.wrong_moves(PHILIDOR).unwrap(), 2, "learning again");
}

#[test]
fn moves_off_the_arrow_in_learn_are_not_wrong_moves() {
    let mut trainer = trainer_with_learned_line();
    trainer.start_learning(PHILIDOR).unwrap();
    let view = trainer.play_move("a2", "a3").unwrap().session;

    assert_eq!(view.wrong_moves, 0);
    assert_eq!(trainer.wrong_moves(PHILIDOR).unwrap(), 0);
}

#[test]
fn practising_an_unknown_line_is_an_error() {
    let mut trainer = trainer();
    assert!(matches!(
        trainer.start_practice("nope").err(),
        Some(TrainerError::UnknownLine(_))
    ));
}
