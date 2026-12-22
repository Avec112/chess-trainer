mod common;

use common::trainer;
use trainer::{Position, RegisterGroup, Side};

const ITALIAN: &str = "italian-giuoco-pianissimo";

#[test]
fn a_shipped_opening_describes_itself_and_its_lines() {
    let trainer = trainer();
    let openings = trainer.openings();
    let italian = openings.iter().find(|o| o.name == "Italian Game").unwrap();

    assert_eq!(italian.eco, "C50");
    assert_eq!(italian.side, Side::White);
    assert_eq!(italian.group, RegisterGroup::White);
    assert!(
        italian
            .lines
            .iter()
            .any(|l| l.id == ITALIAN && l.name == "Giuoco Pianissimo")
    );
}

fn piece_on(position: &Position, square: &str) -> Option<String> {
    position
        .pieces
        .iter()
        .find(|p| p.square == square)
        .map(|p| p.piece.clone())
}

#[test]
fn a_line_starts_from_the_initial_position() {
    let line = trainer().line(ITALIAN).unwrap();
    let start = &line.positions[0];

    assert_eq!(start.pieces.len(), 32);
    assert_eq!(piece_on(start, "e1").as_deref(), Some("wK"));
    assert_eq!(piece_on(start, "d8").as_deref(), Some("bQ"));
    assert_eq!(piece_on(start, "g8").as_deref(), Some("bN"));
    assert_eq!(start.last_move, None);
}

#[test]
fn each_move_leads_to_a_position_with_its_explanation() {
    let line = trainer().line(ITALIAN).unwrap();
    let after_bc4 = &line.positions[5];
    let last_move = after_bc4.last_move.as_ref().unwrap();

    assert_eq!(line.positions.len(), 12);
    assert_eq!(last_move.san, "Bc4");
    assert_eq!(
        (last_move.from.as_str(), last_move.to.as_str()),
        ("f1", "c4")
    );
    assert!(last_move.explanation.contains("f7"));
    assert_eq!(piece_on(after_bc4, "c4").as_deref(), Some("wB"));
    assert_eq!(piece_on(after_bc4, "f1"), None);
}

#[test]
fn castling_moves_both_pieces_and_is_shown_as_the_kings_move() {
    let line = trainer().line(ITALIAN).unwrap();
    let castled = line.positions.last().unwrap();
    let last_move = castled.last_move.as_ref().unwrap();

    assert_eq!(
        (last_move.from.as_str(), last_move.to.as_str()),
        ("e1", "g1")
    );
    assert_eq!(piece_on(castled, "g1").as_deref(), Some("wK"));
    assert_eq!(piece_on(castled, "f1").as_deref(), Some("wR"));
}

#[test]
fn an_unknown_line_is_not_found() {
    assert!(trainer().line("no-such-line").is_none());
}
