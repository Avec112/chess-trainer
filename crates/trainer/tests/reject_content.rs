mod common;

use common::trainer_with;

/// An Opening file for `side` with one Line per entry in `lines`.
/// Moves are separated by spaces and all get an explanation.
fn opening(side: &str, lines: &[(&str, &str)]) -> String {
    let group = if side == "white" {
        "white"
    } else {
        "black-vs-e4"
    };
    let mut file =
        format!("name = \"Test\"\neco = \"A00\"\nside = \"{side}\"\ngroup = \"{group}\"\n");
    for (id, moves) in lines {
        let moves: Vec<_> = moves
            .split(' ')
            .map(|san| format!("[\"{san}\", \"Why.\"]"))
            .collect();
        file += &format!(
            "[[lines]]\nid = \"{id}\"\nname = \"Test\"\nmoves = [{}]\n",
            moves.join(", ")
        );
    }
    file
}

fn rejection(files: &[&str]) -> String {
    match trainer_with(files) {
        Ok(_) => panic!("content was accepted"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn valid_content_is_accepted() {
    let file = opening("white", &[("a", "e4 e5 Nf3"), ("b", "e4 c5 Nf3")]);
    assert_eq!(trainer_with(&[&file]).unwrap().openings()[0].lines.len(), 2);
}

#[test]
fn an_illegal_move_is_rejected() {
    let file = opening("white", &[("bad", "e4 e5 Ke3")]);
    assert_eq!(rejection(&[&file]), "line bad: Ke3 is not a legal move");
}

#[test]
fn a_move_without_an_explanation_is_rejected() {
    let blank = opening("white", &[("bad", "e4")]).replace("Why.", " ");
    assert_eq!(rejection(&[&blank]), "line bad: e4 has no explanation");

    let missing = opening("white", &[("bad", "e4")]).replace(", \"Why.\"", "");
    assert!(rejection(&[&missing]).starts_with("malformed opening file"));
}

#[test]
fn a_line_that_ends_on_an_opponent_move_is_rejected() {
    let white = opening("white", &[("bad", "e4 e5")]);
    assert_eq!(
        rejection(&[&white]),
        "line bad: must end on a move by the player"
    );

    let black = opening("black", &[("bad", "e4 e5 Nf3")]);
    assert_eq!(
        rejection(&[&black]),
        "line bad: must end on a move by the player"
    );
}

#[test]
fn a_line_without_moves_is_rejected() {
    let file = opening("white", &[("bad", "e4")]).replace("[\"e4\", \"Why.\"]", "");
    assert_eq!(
        rejection(&[&file]),
        "line bad: must end on a move by the player"
    );
}

#[test]
fn two_correct_player_moves_in_one_position_are_rejected() {
    let file = opening("white", &[("a", "e4 e5 Nf3"), ("b", "e4 e5 Bc4")]);
    assert_eq!(
        rejection(&[&file]),
        "line b: plays Bc4 where another line in the opening plays Nf3"
    );
}

#[test]
fn two_correct_player_moves_are_rejected_when_move_orders_differ() {
    // Both lines reach the same position after Black's second move.
    let file = opening(
        "white",
        &[("a", "Nf3 Nf6 g3 g6 Bg2"), ("b", "Nf3 g6 g3 Nf6 d3")],
    );
    assert_eq!(
        rejection(&[&file]),
        "line b: plays d3 where another line in the opening plays Bg2"
    );
}

#[test]
fn different_openings_may_disagree() {
    let a = opening("white", &[("a", "e4 e5 Nf3")]);
    let b = opening("white", &[("b", "e4 e5 Bc4")]);
    assert!(trainer_with(&[&a, &b]).is_ok());
}

#[test]
fn a_line_id_used_twice_is_rejected() {
    let a = opening("white", &[("same", "e4 e5 Nf3")]);
    let b = opening("white", &[("same", "d4 d5 c4")]);
    assert_eq!(
        rejection(&[&a, &b]),
        "line same: this id is used more than once"
    );
}

#[test]
fn positions_that_differ_only_in_a_legal_en_passant_capture_may_have_different_moves() {
    // The boards look the same, but exd6 is legal only right after ...d5.
    let file = opening(
        "white",
        &[("a", "e4 e6 e5 d5 exd6"), ("b", "e4 d5 e5 e6 d4")],
    );
    assert_eq!(trainer_with(&[&file]).err().map(|e| e.to_string()), None);
}

#[test]
fn an_opening_in_a_register_group_for_the_other_side_is_rejected() {
    let file =
        opening("white", &[("a", "e4")]).replace("group = \"white\"", "group = \"black-vs-d4\"");
    assert_eq!(
        rejection(&[&file]),
        "opening Test: its side does not match its register group"
    );
}
