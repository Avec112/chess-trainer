mod common;

use common::trainer;
use trainer::{Opening, Position, RegisterGroup, Side, TreeNode};

fn italian_game() -> Opening {
    trainer().opening("italian-game").unwrap().clone()
}

/// The node reached by playing `moves` from the starting position.
fn after<'a>(opening: &'a Opening, moves: &str) -> &'a TreeNode {
    moves
        .split_whitespace()
        .fold(&opening.tree[0], |node, san| {
            node.children
                .iter()
                .map(|&child| &opening.tree[child])
                .find(|child| san_of(child) == san)
                .unwrap_or_else(|| panic!("{san} is not in the tree"))
        })
}

fn san_of(node: &TreeNode) -> &str {
    &node.position.last_move.as_ref().unwrap().san
}

fn replies<'a>(opening: &'a Opening, moves: &str) -> Vec<&'a str> {
    let node = after(opening, moves);
    node.children
        .iter()
        .map(|&child| san_of(&opening.tree[child]))
        .collect()
}

fn piece_on(position: &Position, square: &str) -> Option<String> {
    position
        .pieces
        .iter()
        .find(|p| p.square == square)
        .map(|p| p.piece.clone())
}

#[test]
fn the_register_lists_each_opening_with_its_name_eco_code_and_group() {
    let trainer = trainer();
    let openings = trainer.openings().unwrap();
    let italian = openings.iter().find(|o| o.id == "italian-game").unwrap();

    assert_eq!(italian.name, "Italian Game");
    assert_eq!(italian.eco, "C50");
    assert_eq!(italian.group, RegisterGroup::White);
}

#[test]
fn an_unknown_opening_is_not_found() {
    assert!(trainer().opening("no-such-opening").is_none());
}

#[test]
fn shared_moves_appear_once_and_the_tree_splits_at_the_opponents_replies() {
    let italian = italian_game();

    assert_eq!(replies(&italian, ""), ["e4"]);
    assert_eq!(replies(&italian, "e4 e5 Nf3"), ["Nc6", "d6"]);
    assert_eq!(replies(&italian, "e4 e5 Nf3 Nc6 Bc4"), ["Bc5", "Nf6"]);
    assert_eq!(
        replies(&italian, "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 d5 exd5"),
        ["Nxd5", "Na5"]
    );
}

#[test]
fn every_italian_line_can_be_followed_from_start_to_end() {
    let italian = italian_game();
    let lines: Vec<(&str, String)> = italian
        .lines
        .iter()
        .map(|line| {
            assert_eq!(line.path[0], 0, "a line starts at the starting position");
            let moves: Vec<_> = line.path[1..]
                .iter()
                .map(|&n| san_of(&italian.tree[n]))
                .collect();
            (line.name.as_str(), moves.join(" "))
        })
        .collect();

    assert_eq!(
        lines,
        [
            (
                "Giuoco Pianissimo",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d3 d6 O-O".to_owned()
            ),
            (
                "Fried Liver Attack",
                "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 d5 exd5 Nxd5 Nxf7".to_owned()
            ),
            (
                "Polerio Defense",
                "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 d5 exd5 Na5 Bb5+ c6 dxc6".to_owned()
            ),
            (
                "Philidor Defense",
                "e4 e5 Nf3 d6 d4 exd4 Nxd4 Nf6 Nc3".to_owned()
            ),
        ]
    );
}

#[test]
fn the_tree_starts_from_the_initial_position() {
    let italian = italian_game();
    let start = &italian.tree[0].position;

    assert_eq!(italian.side, Side::White);
    assert_eq!(start.pieces.len(), 32);
    assert_eq!(piece_on(start, "e1").as_deref(), Some("wK"));
    assert_eq!(piece_on(start, "d8").as_deref(), Some("bQ"));
    assert_eq!(piece_on(start, "g8").as_deref(), Some("bN"));
    assert_eq!(start.last_move, None);
}

#[test]
fn each_move_has_its_position_and_explanation() {
    let italian = italian_game();
    let after_bc4 = &after(&italian, "e4 e5 Nf3 Nc6 Bc4").position;
    let last_move = after_bc4.last_move.as_ref().unwrap();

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
    let italian = italian_game();
    let castled = &after(&italian, "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d3 d6 O-O").position;
    let last_move = castled.last_move.as_ref().unwrap();

    assert_eq!(
        (last_move.from.as_str(), last_move.to.as_str()),
        ("e1", "g1")
    );
    assert_eq!(piece_on(castled, "g1").as_deref(), Some("wK"));
    assert_eq!(piece_on(castled, "f1").as_deref(), Some("wR"));
}
