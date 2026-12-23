mod common;

use common::{learn, opening, trainer, trainer_with, trainer_with_frequencies};
use trainer::{Amount, LineToLearn, Trainer};

#[test]
fn the_course_has_three_openings_in_order() {
    let openings = trainer().openings().unwrap();
    let mut course: Vec<_> = openings
        .iter()
        .filter_map(|o| Some((o.course_number?, o.id.as_str())))
        .collect();
    course.sort();
    assert_eq!(
        course,
        [
            (1, "italian-game"),
            (2, "scandinavian-defense"),
            (3, "queens-pawn-game")
        ]
    );
    assert_eq!(openings.len(), 8, "the others are still in the register");
}

fn suggestion(trainer: &Trainer) -> Option<LineToLearn> {
    trainer.start_screen().unwrap().line_to_learn
}

/// Learns what the start screen suggests, `times` times, and returns the Lines.
fn learn_suggestions(trainer: &mut Trainer, times: usize) -> Vec<String> {
    (0..times)
        .map(|_| {
            let line = suggestion(trainer).unwrap().line;
            learn(trainer, &line);
            line
        })
        .collect()
}

/// How many Lines the course has for a beginner.
const COURSE_LINES: usize = 9;

#[test]
fn a_beginner_takes_turns_between_the_course_openings() {
    let mut trainer = trainer();
    assert_eq!(
        learn_suggestions(&mut trainer, COURSE_LINES),
        [
            "italian-fried-liver",
            "scandinavian-main-line",
            "queens-pawn-london",
            "italian-giuoco-pianissimo",
            "scandinavian-e5",
            "queens-pawn-queens-gambit-declined",
            "italian-philidor",
            "scandinavian-nf3",
            "queens-pawn-colle",
        ]
    );
}

#[test]
fn an_opening_that_is_behind_gets_the_next_turn() {
    let mut trainer = trainer();
    learn(&mut trainer, "italian-philidor");
    learn(&mut trainer, "queens-pawn-colle");
    assert_eq!(
        learn_suggestions(&mut trainer, 2),
        ["scandinavian-main-line", "italian-fried-liver"]
    );
}

#[test]
fn after_the_course_other_openings_are_suggested() {
    let mut trainer = trainer();
    learn(&mut trainer, "caro-kann-exchange");
    let course = learn_suggestions(&mut trainer, COURSE_LINES);
    assert!(!course.iter().any(|line| line.starts_with("caro-kann")));

    // First the Opening the player has started, then the register's order.
    assert_eq!(
        learn_suggestions(&mut trainer, 3),
        [
            "caro-kann-advance",
            "caro-kann-classical",
            "ruy-lopez-berlin"
        ]
    );
}

#[test]
fn raising_the_amount_offers_the_rest_of_a_line() {
    let mut trainer = trainer();
    assert!(!suggestion(&trainer).unwrap().is_rest);
    learn_suggestions(&mut trainer, 2);
    trainer.set_amount(Amount::More).unwrap();

    let rest = suggestion(&trainer).unwrap();
    assert_eq!(
        (rest.line.as_str(), rest.is_rest),
        ("italian-fried-liver", true)
    );
    assert_eq!(
        learn_suggestions(&mut trainer, 3),
        [
            "italian-fried-liver",
            "scandinavian-main-line",
            "queens-pawn-london"
        ]
    );
    trainer.set_amount(Amount::ALittle).unwrap();
    let next = suggestion(&trainer).unwrap();
    assert_eq!(
        (next.line.as_str(), next.is_rest),
        ("italian-giuoco-pianissimo", false)
    );
}

#[test]
fn the_rest_is_offered_for_the_equal_line_that_is_learned() {
    let mut trainer = trainer();
    learn(&mut trainer, "italian-polerio");
    trainer.set_amount(Amount::More).unwrap();
    learn(&mut trainer, "scandinavian-main-line");
    learn(&mut trainer, "queens-pawn-london");
    let rest = suggestion(&trainer).unwrap();
    assert_eq!(
        (rest.line.as_str(), rest.is_rest),
        ("italian-polerio", true)
    );
}

fn six_lines() -> String {
    opening(
        "white",
        &["e5", "c5", "e6", "c6", "d6", "d5"]
            .map(|reply| (reply, "e4 X Nf3".replace('X', reply)))
            .each_ref()
            .map(|(id, moves)| (*id, moves.as_str())),
    )
}

#[test]
fn the_app_suggests_a_limited_number_of_lines_per_opening() {
    let mut trainer = trainer_with(&[&six_lines()]).unwrap();
    assert_eq!(
        learn_suggestions(&mut trainer, 5),
        ["e5", "c5", "e6", "c6", "d6"]
    );
    assert_eq!(suggestion(&trainer), None);
    trainer.set_amount(Amount::More).unwrap();
    assert_eq!(suggestion(&trainer).unwrap().line, "d5");

    trainer.set_amount(Amount::ALittle).unwrap();
    learn(&mut trainer, "d5");
    assert_eq!(trainer.learned_lines().unwrap().len(), 6, "learned freely");
}

#[test]
fn a_line_without_a_number_is_suggested_last() {
    let frequencies = "[positions.e4]
        beginner = { games = 1000, moves = { c5 = 60, e6 = 90, c6 = 1, d6 = 2, d5 = 3 } }";
    let mut trainer = trainer_with_frequencies(&[&six_lines()], frequencies);
    trainer.set_amount(Amount::Everything).unwrap();
    assert_eq!(
        learn_suggestions(&mut trainer, 6),
        ["e6", "c5", "d5", "d6", "c6", "e5"]
    );
}

#[test]
fn a_completed_line_is_followed_by_the_most_common_one_in_its_opening() {
    let mut trainer = trainer();
    let next = |trainer: &mut Trainer, line: &str| {
        let next = learn(trainer, line).next_line;
        next.map(|next| (next.line, next.is_rest))
    };
    let line = |id: &str, is_rest| Some((id.to_owned(), is_rest));
    assert_eq!(
        next(&mut trainer, "italian-philidor"),
        line("italian-fried-liver", false)
    );
    trainer.set_amount(Amount::More).unwrap();
    assert_eq!(
        next(&mut trainer, "italian-fried-liver"),
        line("italian-giuoco-pianissimo", false)
    );
    assert_eq!(
        next(&mut trainer, "italian-giuoco-pianissimo"),
        line("italian-philidor", true)
    );
    assert_eq!(next(&mut trainer, "italian-philidor"), None);
}

#[test]
fn practising_an_opening_with_nothing_learned_teaches_its_most_common_line() {
    let mut trainer = trainer();
    let view = trainer.start_opening_practice("italian-game").unwrap();
    assert_eq!(view.line.as_deref(), Some("italian-fried-liver"));
}

#[test]
fn a_suggestion_names_its_opening() {
    let mut trainer = trainer();
    learn_suggestions(&mut trainer, 2);
    // Without it, this would look like White's London System.
    let next = suggestion(&trainer).unwrap();
    assert_eq!(
        (next.name.as_str(), next.opening_name.as_str()),
        ("London System", "Queen's Pawn Game (1...d5)")
    );
}

#[test]
fn the_most_common_of_equal_lines_is_suggested() {
    let start = "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 d5 exd5";
    let (rare, common) = (format!("{start} Na5 Bb5+"), format!("{start} Nxd5 Nxf7"));
    let file = opening("white", &[("rare", &rare), ("common", &common)]);
    let frequencies = format!(
        "[positions.\"{start}\"]
        beginner = {{ games = 1000, moves = {{ Na5 = 100, Nxd5 = 700 }} }}"
    );
    let trainer = trainer_with_frequencies(&[&file], &frequencies);
    assert_eq!(suggestion(&trainer).unwrap().line, "common");
}

#[test]
fn the_rest_of_a_started_line_is_offered_outside_the_number_of_lines() {
    let replies = [
        "e5", "c5", "e6", "c6", "d6", "g6", "g5", "f6", "Nc6", "Nf6", "h5",
    ];
    let lines = replies.map(|reply| (reply, format!("e4 {reply} Nf3 a5 g3 a4 Bg2 a3 O-O")));
    let lines: Vec<_> = lines.iter().map(|(id, moves)| (*id, &moves[..])).collect();
    let mut trainer = trainer_with(&[&opening("white", &lines)]).unwrap();
    learn(&mut trainer, "h5");
    trainer.set_amount(Amount::More).unwrap();

    assert_eq!(learn_suggestions(&mut trainer, 11), replies);
    assert_eq!(suggestion(&trainer), None);
}
