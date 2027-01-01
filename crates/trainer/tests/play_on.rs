mod common;

use common::{learn, opening, play_from_memory, trainer_with, trainer_with_whole_lines};
use trainer::{Explored, Judging, SessionView, Side, Trainer, Turn};

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

fn play(fen: &str, moves: &str) -> Option<Explored> {
    let moves: Vec<_> = moves.split_whitespace().map(str::to_owned).collect();
    trainer::play_on(fen, &moves)
}

fn sans(explored: &Explored) -> Vec<&str> {
    let steps = explored.steps.iter();
    steps.map(|step| step.shown.san.as_str()).collect()
}

fn last_san(fen: &str, moves: &str) -> String {
    (*sans(&play(fen, moves).unwrap()).last().unwrap()).to_owned()
}

fn trainer_with_line(moves: &str) -> Trainer {
    trainer_with(&[&opening("white", &[("a", moves)])]).unwrap()
}

/// Where the player goes on from a complete session.
fn from_end(view: &SessionView, moves: &str) -> Explored {
    assert_eq!(view.turn, Turn::Complete);
    play(view.play_on_from.as_ref().unwrap(), moves).unwrap()
}

#[test]
fn both_sides_move_in_turn() {
    let explored = play(START, "e2e4 e7e5").unwrap();
    assert_eq!(sans(&explored), ["e4", "e5"]);
    assert_eq!((explored.turn, explored.ended), (Side::White, false));
    assert_eq!(explored.legal_moves.len(), 29);
}

#[test]
fn no_moves_give_the_position_itself() {
    let explored = play(START, "").unwrap();
    assert_eq!(explored.steps, []);
    assert_eq!(explored.legal_moves.len(), 20);
    assert_eq!(explored.judging, Judging::NotAsked);
    assert_eq!((explored.white, explored.score), (None, None));
    assert_eq!((explored.next, explored.verdict), (None, None));
}

#[test]
fn castling_is_possible() {
    assert_eq!(last_san("4k3/8/8/8/8/8/8/4K2R w K - 0 1", "e1g1"), "O-O");
}

#[test]
fn a_pawn_becomes_a_queen() {
    let explored = play("7k/P7/8/8/8/8/8/K7 w - - 0 1", "a7a8").unwrap();
    assert_eq!(sans(&explored), ["a8=Q+"]);
    assert_eq!(explored.steps[0].uci, "a7a8q");
}

#[test]
fn en_passant_is_possible_from_the_start() {
    assert_eq!(
        last_san("4k3/8/8/8/3Pp3/8/8/4K3 b - d3 0 1", "e4d3"),
        "exd3"
    );
}

#[test]
fn mate_ends_it() {
    let explored = play("6k1/5ppp/8/8/8/8/8/R5K1 w - - 0 1", "a1a8").unwrap();
    assert_eq!(sans(&explored), ["Ra8#"]);
    assert!(explored.ended);
    assert_eq!(explored.legal_moves, []);
}

#[test]
fn stalemate_ends_it() {
    let explored = play("7k/8/8/6Q1/8/8/8/K7 w - - 0 1", "g5g6").unwrap();
    assert_eq!(sans(&explored), ["Qg6"]);
    assert!(explored.ended);
    assert_eq!(explored.legal_moves, []);
}

#[test]
fn what_is_not_legal_gives_nothing() {
    assert_eq!(play(START, "e2e5"), None);
    assert_eq!(play("not a position", ""), None);
}

#[test]
fn a_line_goes_on_from_its_end_only_when_it_is_complete() {
    let mut trainer = trainer_with_line("e4 e5 Nf3");
    assert_eq!(trainer.start_learning("a").unwrap().play_on_from, None);
    let learned = learn(&mut trainer, "a");
    assert_eq!(sans(&from_end(&learned, "b8c6")), ["Nc6"]);
}

#[test]
fn practice_and_snapshots_go_on_too() {
    let mut trainer = trainer_with_line("e4 e5 Nf3");
    learn(&mut trainer, "a");
    let started = trainer.start_practice("a").unwrap();
    let views = play_from_memory(&mut trainer, started);
    assert_eq!(from_end(views.last().unwrap(), "").turn, Side::Black);

    let asked = trainer.start_snapshots(None).unwrap().unwrap();
    assert_eq!(asked.play_on_from, None);
    let result = trainer.play_snapshot_move("g1", "f3", 0).unwrap();
    assert_eq!(from_end(&result.session, "").turn, Side::Black);
}

#[test]
fn every_shipped_line_can_be_gone_on_from() {
    let mut trainer = trainer_with_whole_lines();
    let openings = trainer.openings().unwrap().into_iter();
    let openings: Vec<_> = openings.map(|summary| summary.id).collect();
    for opening in openings {
        let lines = trainer.opening(&opening).unwrap().lines.iter();
        let lines: Vec<_> = lines.map(|line| line.id.clone()).collect();
        for line in lines {
            let learned = learn(&mut trainer, &line);
            if learned.position.last_move.unwrap().san.ends_with('#') {
                assert_eq!(learned.play_on_from, None, "{line}");
                continue;
            }
            let from = learned.play_on_from.expect(&line);
            assert!(!play(&from, "").expect(&line).ended, "{line}");
            // The moves that follow are numbered from it.
            let side = if learned.step.is_multiple_of(2) {
                "w"
            } else {
                "b"
            };
            let number = (learned.step / 2 + 1).to_string();
            let fields: Vec<_> = from.split(' ').collect();
            assert_eq!((fields[1], fields[5]), (side, number.as_str()), "{line}");
        }
    }
}
