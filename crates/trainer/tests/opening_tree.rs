mod common;

use common::{opening, trainer, trainer_with, trainer_with_frequencies};
use trainer::{Level, MoveNode, Side, Trainer};

/// The node that these moves lead to.
fn node<'a>(tree: &'a [MoveNode], moves: &str) -> &'a MoveNode {
    moves.split_whitespace().fold(&tree[0], |node, san| {
        let mut children = node.children.iter().map(|&child| &tree[child]);
        let found = children.find(|child| self::san(child) == san);
        found.unwrap_or_else(|| panic!("no {san} in {moves}"))
    })
}

fn san(node: &MoveNode) -> &str {
    &node.position.last_move.as_ref().unwrap().san
}

fn replies<'a>(tree: &'a [MoveNode], moves: &str) -> Vec<&'a str> {
    let children = node(tree, moves).children.iter();
    children.map(|&child| san(&tree[child])).collect()
}

fn three_openings() -> [String; 3] {
    [
        opening("white", &[("a", "e4 e5 Nf3 Nc6 Bb5")]),
        opening("white", &[("b", "e4 e5 Nf3 Nc6 Bc4"), ("c", "e4 c5 Nf3")]),
        opening("black", &[("d", "e4 e5 Nf3 Nf6")]),
    ]
}

fn three() -> Trainer {
    let files = three_openings();
    trainer_with(&files.each_ref().map(String::as_str)).unwrap()
}

#[test]
fn openings_for_a_side_share_the_moves_they_have_in_common() {
    let tree = three().opening_tree(Side::White);
    assert_eq!(tree.len(), 9);
    assert_eq!(replies(&tree, ""), ["e4"]);
    assert_eq!(replies(&tree, "e4"), ["e5", "c5"]);
    assert_eq!(replies(&tree, "e4 e5 Nf3 Nc6"), ["Bb5", "Bc4"]);
    let (first, second) = ("e4 e5 Nf3 Nc6 Bb5", "e4 e5 Nf3 Nc6 Bc4");
    assert_eq!(node(&tree, "e4 e5 Nf3").openings, [first, second]);
    assert_eq!(node(&tree, second).openings, [second]);
    assert_eq!(node(&tree, "e4 c5").openings, [second]);
}

#[test]
fn each_side_has_its_own_tree() {
    let tree = three().opening_tree(Side::Black);
    assert_eq!(replies(&tree, "e4 e5 Nf3"), ["Nf6"]);
    assert_eq!(tree.len(), 5);
}

#[test]
fn every_node_knows_the_one_before() {
    let tree = three().opening_tree(Side::White);
    assert_eq!(tree[0].parent, None);
    for (index, node) in tree.iter().enumerate() {
        for &child in &node.children {
            assert_eq!(tree[child].parent, Some(index));
        }
    }
}

#[test]
fn the_first_opening_in_the_register_explains_a_shared_move() {
    let first = opening("white", &[("a", "e4 e5 Nf3")]).replace("Why.", "First.");
    let second = opening("white", &[("b", "e4 e5 Nc3")]).replace("Why.", "Second.");
    let tree = trainer_with(&[&first, &second])
        .unwrap()
        .opening_tree(Side::White);
    let explanation = |moves| {
        let last_move = node(&tree, moves).position.last_move.as_ref();
        last_move.unwrap().explanation.clone()
    };
    assert_eq!(explanation("e4 e5"), "First.");
    assert_eq!(explanation("e4 e5 Nc3"), "Second.");
}

#[test]
fn the_same_position_reached_by_other_moves_stays_apart() {
    let first = opening("white", &[("a", "e4 e5 Nf3 Nc6 Bc4")]);
    let second = opening("white", &[("b", "Nf3 Nc6 e4 e5 Bc4")]);
    let tree = trainer_with(&[&first, &second])
        .unwrap()
        .opening_tree(Side::White);
    assert_eq!(tree.len(), 11);
    assert_eq!(node(&tree, "e4 e5 Nf3 Nc6 Bc4").openings.len(), 1);
}

#[test]
fn every_level_has_shares_where_enough_games_are_counted() {
    let files = three_openings();
    let frequencies = "[positions.\"e4\"]\n\
         beginner = { games = 1000, moves = { e5 = 600 } }\n\
         improving = { games = 99, moves = { e5 = 50 } }\n\
         [positions.\"e4 e5 Nf3 Nc6\"]\n\
         experienced = { games = 100, moves = { Bb5 = 25, Bc4 = 0 } }\n";
    let trainer = trainer_with_frequencies(&files.each_ref().map(String::as_str), frequencies);
    // The player is a beginner, whose guide has no numbers.
    let tree = trainer.opening_tree(Side::White);
    let shares = |moves| {
        let shares = &node(&tree, moves).shares;
        Level::ALL.map(|level| shares.get(&level).copied())
    };
    assert_eq!(shares("e4 e5"), [Some(0.6), None, None]);
    // Not counted yet.
    assert_eq!(shares("e4 c5"), [None, None, None]);
    // The player's own moves.
    assert_eq!(shares("e4 e5 Nf3 Nc6 Bb5"), [None, None, Some(0.25)]);
    assert_eq!(shares("e4 e5 Nf3 Nc6 Bc4"), [None, None, Some(0.0)]);
    assert_eq!(shares("e4"), [None, None, None]);
}

#[test]
fn the_shipped_third_moves_have_numbers_at_every_level() {
    let tree = trainer().opening_tree(Side::White);
    let third = ["Bb5", "Bc4", "d4"].map(|san| node(&tree, &format!("e4 e5 Nf3 Nc6 {san}")));
    for (node, id) in third
        .iter()
        .zip(["ruy-lopez", "italian-game", "scotch-game"])
    {
        assert!(node.openings.iter().any(|opening| opening == id), "{id}");
        assert_eq!(node.shares.len(), Level::ALL.len(), "{id}");
    }
}

/// Further on, some positions are too rare to have numbers.
#[test]
fn the_first_choices_of_the_player_are_all_counted() {
    for side in [Side::White, Side::Black] {
        let tree = trainer().opening_tree(side);
        let mut waiting = vec![(0, 0)];
        while let Some((index, step)) = waiting.pop() {
            let children = &tree[index].children;
            if children.len() > 1 && side.plays_after(step) && step < 4 {
                for &child in children {
                    let node = &tree[child];
                    assert!(!node.shares.is_empty(), "{} at {step}", san(node));
                }
            }
            waiting.extend(children.iter().map(|&child| (child, step + 1)));
        }
    }
}
