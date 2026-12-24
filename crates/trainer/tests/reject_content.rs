mod common;

use common::{environment, opening, trainer_with};
use trainer::{Content, Trainer};

fn rejection(files: &[&str]) -> String {
    match trainer_with(files) {
        Ok(_) => panic!("content was accepted"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn valid_content_is_accepted() {
    let file = opening("white", &[("a", "e4 e5 Nf3"), ("b", "e4 c5 Nf3")]);
    assert_eq!(trainer_with(&[&file]).unwrap().openings().unwrap().len(), 1);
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
    assert!(rejection(&[&missing]).starts_with("malformed content file"));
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

#[test]
fn a_move_explained_in_an_earlier_line_needs_no_new_explanation() {
    let file = opening("white", &[("a", "e4 e5 Nf3"), ("b", "e4 c5 Nc3")]);
    let shared = file.replacen("[\"e4\", \"Why.\"], [\"c5\"", "\"e4\", [\"c5\"", 1);
    assert_ne!(shared, file);
    assert_eq!(trainer_with(&[&shared]).err().map(|e| e.to_string()), None);
}

#[test]
fn a_new_move_without_an_explanation_is_rejected() {
    let file = opening("white", &[("a", "e4 e5 Nf3"), ("b", "e4 c5 Nc3")]);
    let unexplained = file.replace("[\"c5\", \"Why.\"]", "\"c5\"");
    assert_eq!(rejection(&[&unexplained]), "line b: c5 has no explanation");
}

#[test]
fn two_different_explanations_of_a_shared_move_are_rejected() {
    let file = opening("white", &[("a", "e4 e5 Nf3"), ("b", "e4 c5 Nc3")]);
    let reworded = file.replacen(
        "[\"e4\", \"Why.\"], [\"c5\"",
        "[\"e4\", \"Other.\"], [\"c5\"",
        1,
    );
    assert_eq!(
        rejection(&[&reworded]),
        "line b: e4 already has another explanation"
    );
}

#[test]
fn a_line_contained_in_another_line_is_rejected() {
    let longer_first = opening("white", &[("long", "e4 e5 Nf3"), ("short", "e4")]);
    assert_eq!(
        rejection(&[&longer_first]),
        "line short: is contained in another line"
    );

    let shorter_first = opening("white", &[("short", "e4"), ("long", "e4 e5 Nf3")]);
    assert_eq!(
        rejection(&[&shorter_first]),
        "line short: is contained in another line"
    );
}

#[test]
fn an_opening_id_used_twice_is_rejected() {
    let a = opening("white", &[("a", "e4 e5 Nf3")]);
    let b = opening("white", &[("b", "e4 e5 Nf3")]);
    assert_eq!(
        rejection(&[&a, &b]),
        "opening e4 e5 Nf3: this id is used more than once"
    );
}

#[test]
fn an_opening_without_lines_is_rejected() {
    let file = "id = \"a\"\nname = \"Test\"\neco = \"A00\"\narticle = \"https://en.wikipedia.org/wiki/Test\"\nside = \"white\"\ngroup = \"white\"\nshows = 1\nlines = []\n";
    assert_eq!(rejection(&[file]), "opening a: has no lines");
}

#[test]
fn lines_that_start_with_different_moves_are_rejected() {
    let file = opening("black", &[("a", "e4 e5"), ("b", "d4 d5")]);
    assert_eq!(
        rejection(&[&file]),
        "line b: starts with another move than the rest of the opening"
    );
}

#[test]
fn an_article_outside_wikipedia_is_rejected() {
    let file = opening("white", &[("a", "e4")]);
    for address in [
        "http://en.wikipedia.org/wiki/Test",
        "https://en.wikipedia.org.example.com/wiki/Test",
        "https://en.wikipedia.org/wiki/",
    ] {
        let file = file.replace("https://en.wikipedia.org/wiki/Test", address);
        assert_eq!(
            rejection(&[&file]),
            "opening e4: its article is not on Wikipedia"
        );
    }
}

#[test]
fn a_typical_position_outside_the_first_line_is_rejected() {
    let file = opening("white", &[("a", "e4 e5 Nf3"), ("b", "e4 c5 Nf3 d6 d4")]);
    for shows in ["0", "4"] {
        let file = file.replace("shows = 1", &format!("shows = {shows}"));
        assert_eq!(
            rejection(&[&file]),
            "opening e4 e5 Nf3: shows a position that is not in its first line"
        );
    }
    let last = file.replace("shows = 1", "shows = 3");
    assert!(trainer_with(&[&last]).is_ok());
}

/// Why a course is rejected in a register with one Opening, called `e4`.
fn course_rejection(course: &str) -> String {
    let content = Content {
        openings: &[&opening("white", &[("a", "e4")])],
        course: Some(course),
        ..Content::default()
    };
    match Trainer::with_content(environment(":memory:"), content) {
        Ok(_) => panic!("the course was accepted"),
        Err(error) => error.to_string(),
    }
}

#[test]
fn a_course_with_an_unknown_opening_is_rejected() {
    assert_eq!(
        course_rejection("openings = [['e4', 'nope']]"),
        "course: there is no opening called nope"
    );
}

#[test]
fn a_course_that_lists_an_opening_twice_is_rejected() {
    assert_eq!(
        course_rejection("openings = [['e4'], ['e4']]"),
        "course: e4 is listed more than once"
    );
}

#[test]
fn a_place_in_the_course_without_openings_is_rejected() {
    assert_eq!(
        course_rejection("openings = [['e4'], []]"),
        "course: place 2 has no openings"
    );
}

#[test]
fn a_malformed_course_is_rejected() {
    for course in ["", "openings = ['e4']", "openings = []\nextra = 1"] {
        assert!(course_rejection(course).starts_with("malformed content file"));
    }
}
