mod common;

use common::{environment, opening, trainer, trainer_with};
use trainer::{LearnView, MoveOutcome, Trainer, TrainerError, Turn};

const PHILIDOR: &str = "italian-philidor";

/// Follows the arrows from wherever the session is to the end of the Line.
fn follow_arrows(trainer: &mut Trainer, mut view: LearnView) -> LearnView {
    while let Some(next) = view.next_move.clone() {
        view = match view.turn {
            Turn::Player => trainer.play_move(&next.from, &next.to).unwrap().session,
            Turn::Opponent => trainer.play_opponent_move().unwrap(),
            Turn::Complete => panic!("a complete line has no next move"),
        };
    }
    view
}

fn learn(trainer: &mut Trainer, line: &str) {
    let view = trainer.start_learning(line).unwrap();
    assert_eq!(follow_arrows(trainer, view).turn, Turn::Complete);
}

fn arrow(view: &LearnView) -> (&str, &str) {
    let next = view.next_move.as_ref().unwrap();
    (&next.from, &next.to)
}

#[test]
fn learn_starts_with_an_arrow_for_the_players_first_move() {
    let mut trainer = trainer();
    let view = trainer.start_learning(PHILIDOR).unwrap();

    assert_eq!(view.turn, Turn::Player);
    assert_eq!(arrow(&view), ("e2", "e4"));
    assert!(view.next_move.unwrap().explanation.contains("center"));
    assert_eq!(view.position.last_move, None);
}

#[test]
fn as_black_the_opponent_moves_first() {
    let file = opening("black", &[("a", "e4 e5")]);
    let mut trainer = trainer_with(&[&file]).unwrap();

    let view = trainer.start_learning("a").unwrap();
    assert_eq!(view.turn, Turn::Opponent);
    assert_eq!(arrow(&view), ("e2", "e4"));

    let view = trainer.play_opponent_move().unwrap();
    assert_eq!(view.turn, Turn::Player);
    assert_eq!(arrow(&view), ("e7", "e5"));
    assert_eq!(view.position.last_move.unwrap().san, "e4");
}

#[test]
fn following_the_arrow_hands_the_turn_to_the_opponent() {
    let mut trainer = trainer();
    trainer.start_learning(PHILIDOR).unwrap();
    let played = trainer.play_move("e2", "e4").unwrap();

    assert_eq!(played.outcome, MoveOutcome::Correct);
    assert_eq!(played.session.turn, Turn::Opponent);
    assert_eq!(arrow(&played.session), ("e7", "e5"));
    assert_eq!(played.session.position.last_move.unwrap().san, "e4");
}

#[test]
fn a_legal_move_off_the_line_is_shown_and_taken_back() {
    let mut trainer = trainer();
    let before = trainer.start_learning(PHILIDOR).unwrap();
    let played = trainer.play_move("d2", "d4").unwrap();

    let MoveOutcome::TakenBack { attempted } = played.outcome else {
        panic!("expected the move to be taken back");
    };
    assert!(
        attempted
            .pieces
            .iter()
            .any(|p| p.square == "d4" && p.piece == "wP")
    );
    assert_eq!(played.session, before);
}

#[test]
fn an_illegal_move_changes_nothing() {
    let mut trainer = trainer();
    let before = trainer.start_learning(PHILIDOR).unwrap();

    for (from, to) in [("e2", "e5"), ("e7", "e5"), ("e4", "e5"), ("nonsense", "e4")] {
        let played = trainer.play_move(from, to).unwrap();
        assert_eq!(played.outcome, MoveOutcome::Illegal, "{from}-{to}");
        assert_eq!(played.session, before);
    }
}

#[test]
fn the_player_cannot_move_for_the_opponent() {
    let mut trainer = trainer();
    trainer.start_learning(PHILIDOR).unwrap();
    trainer.play_move("e2", "e4").unwrap();

    assert_eq!(
        trainer.play_move("e7", "e5").unwrap().outcome,
        MoveOutcome::Illegal
    );
}

#[test]
fn asking_for_an_opponent_move_on_the_players_turn_changes_nothing() {
    let mut trainer = trainer();
    let before = trainer.start_learning(PHILIDOR).unwrap();
    assert_eq!(trainer.play_opponent_move().unwrap(), before);
}

#[test]
fn legal_moves_are_offered_only_on_the_players_turn() {
    let mut trainer = trainer();
    let view = trainer.start_learning(PHILIDOR).unwrap();
    let from_g1: Vec<_> = view
        .legal_moves
        .iter()
        .filter(|m| m.from == "g1")
        .map(|m| m.to.as_str())
        .collect();
    assert_eq!(view.legal_moves.len(), 20);
    assert_eq!(from_g1.len(), 2);
    assert!(from_g1.contains(&"f3") && from_g1.contains(&"h3"));

    assert!(
        trainer
            .play_move("e2", "e4")
            .unwrap()
            .session
            .legal_moves
            .is_empty()
    );
}

#[test]
fn castling_is_played_by_moving_the_king_two_squares() {
    let mut trainer = trainer();
    let mut view = trainer.start_learning("italian-giuoco-pianissimo").unwrap();
    while arrow(&view) != ("e1", "g1") {
        let next = view.next_move.clone().unwrap();
        view = match view.turn {
            Turn::Player => trainer.play_move(&next.from, &next.to).unwrap().session,
            _ => trainer.play_opponent_move().unwrap(),
        };
    }
    assert!(
        view.legal_moves
            .iter()
            .any(|m| m.from == "e1" && m.to == "g1")
    );

    let played = trainer.play_move("e1", "g1").unwrap();
    assert_eq!(played.outcome, MoveOutcome::Correct);
    assert_eq!(played.session.turn, Turn::Complete);
}

#[test]
fn completing_a_line_makes_it_learned() {
    let mut trainer = trainer();
    assert!(trainer.learned_lines().unwrap().is_empty());

    learn(&mut trainer, PHILIDOR);

    assert_eq!(trainer.learned_lines().unwrap(), [PHILIDOR]);
}

#[test]
fn learning_a_line_again_keeps_it_learned_once() {
    let mut trainer = trainer();
    learn(&mut trainer, PHILIDOR);
    learn(&mut trainer, PHILIDOR);
    assert_eq!(trainer.learned_lines().unwrap(), [PHILIDOR]);
}

#[test]
fn leaving_a_line_early_does_not_make_it_learned() {
    let mut trainer = trainer();
    trainer.start_learning(PHILIDOR).unwrap();
    trainer.play_move("e2", "e4").unwrap();
    trainer.play_opponent_move().unwrap();

    learn(&mut trainer, "italian-fried-liver");

    assert_eq!(trainer.learned_lines().unwrap(), ["italian-fried-liver"]);
}

#[test]
fn learned_lines_survive_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    // The app-data folder does not exist the first time the app starts.
    let database = folder.path().join("new folder").join("progress.sqlite");

    let mut first = Trainer::open(environment(&database)).unwrap();
    learn(&mut first, PHILIDOR);
    drop(first);

    let second = Trainer::open(environment(&database)).unwrap();
    assert_eq!(second.learned_lines().unwrap(), [PHILIDOR]);
}

#[test]
fn progress_from_a_newer_version_of_the_app_is_left_alone() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    drop(Trainer::open(environment(&database)).unwrap());
    let connection = rusqlite::Connection::open(&database).unwrap();
    connection
        .pragma_update(None, "user_version", 9999)
        .unwrap();
    drop(connection);

    let reopened = Trainer::open(environment(&database));
    assert!(matches!(reopened.err(), Some(TrainerError::NewerProgress)));
}

#[test]
fn the_register_counts_learned_lines_per_opening() {
    let mut trainer = trainer();
    learn(&mut trainer, PHILIDOR);

    let openings = trainer.openings().unwrap();
    let italian = openings.iter().find(|o| o.id == "italian-game").unwrap();
    assert_eq!((italian.learned_lines, italian.lines), (1, 4));
}

#[test]
fn an_unknown_line_and_a_missing_session_are_errors() {
    let mut trainer = trainer();
    assert!(matches!(
        trainer.play_move("e2", "e4").err(),
        Some(TrainerError::NoSession)
    ));
    assert!(matches!(
        trainer.start_learning("nope").err(),
        Some(TrainerError::UnknownLine(_))
    ));
}
