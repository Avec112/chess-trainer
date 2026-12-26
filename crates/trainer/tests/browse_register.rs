mod common;

use common::{opening_with, trainer, trainer_with};
use trainer::{LearningCurve, Opening, Position, RegisterGroup, Side, TreeNode};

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
    assert_eq!(
        replies(&italian, "e4 e5 Nf3"),
        ["Nc6", "d6", "Nf6", "Bc5", "d5", "Qf6", "f6"]
    );
    assert_eq!(
        replies(&italian, "e4 e5 Nf3 Nc6 Bc4"),
        ["Bc5", "Nf6", "h6", "d6", "Nd4", "f5", "Be7"]
    );
    assert_eq!(
        replies(&italian, "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 d5 exd5"),
        ["Nxd5", "Na5"]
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

/// The Opening in a file with these fields.
fn opening_from(fields: &str) -> Opening {
    let trainer = trainer_with(&[&opening_with(fields)]).unwrap();
    trainer.opening("e4").unwrap().clone()
}

#[test]
fn an_opening_has_its_guidance() {
    let opening = opening_from(
        "recommended_by = [
            'https://www.365chess.com/view/?p=1',
            'https://www.chess.com/article/view/test',
        ]
        recommended_as = 'Another Name'
        [assessment]
        author = 'GM Test'
        learning_curve = 'moderate-to-high'
        ratings = [400, 2000]
        page = 'https://taketaketake.com/openings/test'",
    );
    let assessment = opening.assessment.unwrap();

    assert_eq!(opening.description, "About.");
    assert_eq!(assessment.author, "GM Test");
    assert_eq!(assessment.learning_curve, LearningCurve::ModerateToHigh);
    assert_eq!(assessment.ratings, [400, 2000]);
    assert_eq!(assessment.page, "https://taketaketake.com/openings/test");
    let recommendations: Vec<_> = opening
        .recommendations
        .iter()
        .map(|by| (by.source.as_str(), by.page.as_str()))
        .collect();
    assert_eq!(
        recommendations,
        [
            ("365Chess", "https://www.365chess.com/view/?p=1"),
            ("Chess.com", "https://www.chess.com/article/view/test"),
        ]
    );
    assert_eq!(opening.recommended_as.as_deref(), Some("Another Name"));
}

#[test]
fn an_opening_may_lack_an_assessment_and_recommendations() {
    let opening = opening_from("");

    assert_eq!(opening.assessment, None);
    assert_eq!(opening.recommendations, []);
    assert_eq!(opening.recommended_as, None);
}

#[test]
fn the_register_tells_the_learning_curve() {
    let openings = trainer().openings().unwrap();
    let curve_of = |id| {
        let opening = openings.iter().find(|opening| opening.id == id);
        opening.unwrap().learning_curve
    };

    assert_eq!(curve_of("italian-game"), Some(LearningCurve::EasyToMedium));
    assert_eq!(curve_of("kings-pawn-game"), None);
}

#[test]
fn an_opening_lists_every_page_it_links_to() {
    let with_all = opening_from(
        "recommended_by = [
            'https://www.365chess.com/view/?p=1',
            'https://www.chess.com/article/view/test',
        ]
        [assessment]
        author = 'GM Test'
        learning_curve = 'easy'
        ratings = [400, 2000]
        page = 'https://taketaketake.com/openings/test'",
    );
    let pages: Vec<_> = with_all.pages().collect();
    assert_eq!(
        pages,
        [
            "https://en.wikipedia.org/wiki/Test",
            "https://taketaketake.com/openings/test",
            "https://www.365chess.com/view/?p=1",
            "https://www.chess.com/article/view/test",
        ]
    );

    let with_article = opening_from("");
    let pages: Vec<_> = with_article.pages().collect();
    assert_eq!(pages, ["https://en.wikipedia.org/wiki/Test"]);
}
