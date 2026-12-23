mod common;

use std::path::Path;

use common::{Calendar, learn, opening, trainer, trainer_with, trainer_with_frequencies};
use trainer::{Amount, Content, Level, LineGuide, Trainer, TrainerError};

/// The id of the Opening below: the first Line's moves.
const OPENING: &str = "e4 c5 Nf3";

fn three_replies() -> String {
    opening(
        "white",
        &[
            ("c5", "e4 c5 Nf3"),
            ("e5", "e4 e5 Nf3"),
            ("d5", "e4 d5 exd5"),
        ],
    )
}

/// The numbers after 1. e4 at one Level.
fn after_e4(level: &str, games: u32, moves: &str) -> String {
    format!("[positions.\"e4\"]\n{level} = {{ games = {games}, moves = {{ {moves} }} }}\n")
}

fn guided(level: Level, frequencies: &str) -> Trainer {
    let mut trainer = trainer_with_frequencies(&[&three_replies()], frequencies);
    trainer.set_level(level).unwrap();
    trainer
}

/// Each reply with whether it is the most common, and its percentage.
fn replies(trainer: &Trainer, opening: &str) -> Vec<(String, bool, Option<u32>)> {
    let tree = &trainer.opening(opening).unwrap().tree;
    let guide = trainer.guide(opening).unwrap();
    let reply = |reply: &trainer::Reply| {
        let last_move = tree[reply.node].position.last_move.as_ref();
        let san = last_move.unwrap().san.clone();
        (san, reply.most_common, reply.percent)
    };
    guide.replies.iter().map(reply).collect()
}

fn sans(trainer: &Trainer) -> Vec<String> {
    let replies = replies(trainer, OPENING).into_iter();
    replies.map(|(san, _, _)| san).collect()
}

fn line_ids(trainer: &Trainer) -> Vec<String> {
    let lines = trainer.guide(OPENING).unwrap().lines.into_iter();
    lines.map(|line| line.id).collect()
}

fn marked(trainer: &Trainer) -> Vec<String> {
    let replies = replies(trainer, OPENING).into_iter();
    replies
        .filter(|reply| reply.1)
        .map(|(san, _, _)| san)
        .collect()
}

fn percentages(trainer: &Trainer) -> Vec<Option<u32>> {
    let replies = replies(trainer, OPENING).into_iter();
    replies.map(|(_, _, percent)| percent).collect()
}

const NUMBERS: &str = "e5 = 570, c5 = 60, d5 = 120";

#[test]
fn replies_come_in_order_of_frequency() {
    let trainer = guided(Level::Beginner, &after_e4("beginner", 1000, NUMBERS));
    assert_eq!(sans(&trainer), ["e5", "d5", "c5"]);
    assert_eq!(line_ids(&trainer), ["e5", "d5", "c5"]);
}

#[test]
fn a_beginner_sees_a_mark_and_no_numbers() {
    let trainer = guided(Level::Beginner, &after_e4("beginner", 1000, NUMBERS));
    assert_eq!(marked(&trainer), ["e5"]);
    assert_eq!(percentages(&trainer), [None, None, None]);
}

#[test]
fn other_levels_see_percentages_and_no_mark() {
    for (level, name) in [
        (Level::Improving, "improving"),
        (Level::Experienced, "experienced"),
    ] {
        let trainer = guided(level, &after_e4(name, 1000, NUMBERS));
        assert_eq!(percentages(&trainer), [Some(57), Some(12), Some(6)]);
        assert!(marked(&trainer).is_empty());
    }
}

#[test]
fn each_level_has_its_own_numbers() {
    let frequencies = after_e4("beginner", 1000, NUMBERS)
        + "improving = { games = 1000, moves = { c5 = 500, e5 = 300, d5 = 100 } }\n";
    let mut trainer = guided(Level::Beginner, &frequencies);
    assert_eq!(sans(&trainer), ["e5", "d5", "c5"]);
    trainer.set_level(Level::Improving).unwrap();
    assert_eq!(sans(&trainer), ["c5", "e5", "d5"]);
}

#[test]
fn nothing_is_most_common_when_the_most_common_reply_is_missing() {
    let numbers = format!("{NUMBERS}, e6 = 700");
    let trainer = guided(Level::Beginner, &after_e4("beginner", 2000, &numbers));
    assert_eq!(sans(&trainer), ["e5", "d5", "c5"]);
    assert!(marked(&trainer).is_empty());
}

#[test]
fn replies_without_numbers_come_last() {
    let trainer = guided(
        Level::Improving,
        &after_e4("improving", 1000, "e5 = 570, c5 = 60"),
    );
    assert_eq!(sans(&trainer), ["e5", "c5", "d5"]);
    assert_eq!(percentages(&trainer), [Some(57), Some(6), None]);
}

#[test]
fn fewer_than_100_games_give_no_numbers() {
    let moves = "e5 = 57, c5 = 6, d5 = 12";
    for (games, order, shares) in [
        (99, ["c5", "e5", "d5"], [None, None, None]),
        (100, ["e5", "d5", "c5"], [Some(57), Some(12), Some(6)]),
    ] {
        let trainer = guided(Level::Improving, &after_e4("improving", games, moves));
        assert_eq!(sans(&trainer), order);
        assert_eq!(percentages(&trainer), shares);
        let trainer = guided(Level::Beginner, &after_e4("beginner", games, moves));
        assert_eq!(sans(&trainer), order);
        assert_eq!(marked(&trainer).is_empty(), games < 100);
    }
}

#[test]
fn a_single_reply_is_not_marked_for_a_beginner() {
    let trainer = trainer_with_frequencies(
        &[&opening("white", &[("a", "e4 e5 Nf3")])],
        &after_e4("beginner", 1000, "e5 = 1000"),
    );
    assert_eq!(
        replies(&trainer, "e4 e5 Nf3"),
        [("e5".to_owned(), false, None)]
    );
}

#[test]
fn as_black_the_replies_are_whites_moves() {
    let file = opening("black", &[("a", "e4 e5 Bc4 Nf6"), ("b", "e4 e5 Nf3 Nc6")]);
    let frequencies = "
        [positions.\"\"]
        improving = { games = 1000, moves = { e4 = 650 } }
        [positions.\"e4 e5\"]
        improving = { games = 1000, moves = { Nf3 = 600, Bc4 = 200 } }";
    let mut trainer = trainer_with_frequencies(&[&file], frequencies);
    trainer.set_level(Level::Improving).unwrap();
    let expected = [("e4", 65), ("Nf3", 60), ("Bc4", 20)]
        .map(|(san, percent)| (san.to_owned(), false, Some(percent)));
    assert_eq!(replies(&trainer, "e4 e5 Bc4 Nf6"), expected);
}

#[test]
fn check_signs_do_not_hide_numbers() {
    let moves = "e4 e5 Bc4 Nc6 Bxf7+ Kxf7 Qf3+ Qf6 Nc3";
    let frequencies = "
        [positions.\"e4 e5 Bc4 Nc6 Bxf7\"]
        improving = { games = 100, moves = { Kxf7 = 99 } }
        [positions.\"e4 e5 Bc4 Nc6 Bxf7 Kxf7 Qf3\"]
        improving = { games = 100, moves = { Qf6 = 40 } }";
    let file = opening("white", &[("a", moves)]);
    let mut trainer = trainer_with_frequencies(&[&file], frequencies);
    trainer.set_level(Level::Improving).unwrap();
    let percentages: Vec<_> = replies(&trainer, moves).iter().map(|r| r.2).collect();
    assert_eq!(percentages, [None, None, Some(99), Some(40)]);
}

#[test]
fn without_frequencies_the_guide_follows_the_file() {
    let mut trainer = trainer_with(&[&three_replies()]).unwrap();
    trainer.set_level(Level::Improving).unwrap();
    assert_eq!(sans(&trainer), ["c5", "e5", "d5"]);
    assert_eq!(percentages(&trainer), [None, None, None]);
    assert_eq!(line_ids(&trainer), ["c5", "e5", "d5"]);
}

#[test]
fn the_guide_of_an_unknown_opening_is_an_error() {
    assert!(matches!(
        trainer().guide("nope"),
        Err(TrainerError::UnknownOpening(_))
    ));
}

#[test]
fn malformed_frequencies_are_rejected() {
    let file = three_replies();
    let environment = common::environment(":memory:");
    let result = Trainer::with_content(
        environment,
        Content {
            openings: &[&file],
            frequencies: Some("positions = 1"),
            ..Content::default()
        },
    );
    let error = result.err().unwrap().to_string();
    assert!(error.starts_with("malformed content file"), "{error}");
}

/// The moves of the Italian Game that come after the end of every Line.
fn later_moves(trainer: &Trainer) -> Vec<String> {
    let opening = trainer.opening("italian-game").unwrap();
    let later = trainer.guide("italian-game").unwrap().later_moves;
    later
        .iter()
        .map(|&node| opening.san(node).to_owned())
        .collect()
}

#[test]
fn moves_after_the_end_of_every_line_are_later_moves() {
    let mut trainer = trainer();
    let giuoco = ["Nf6", "d3", "d6", "O-O"];
    let fried_liver = ["d5", "exd5", "Nxd5", "Nxf7"];
    let polerio = ["Na5", "Bb5+", "c6", "dxc6"];
    let philidor = ["Nf6", "Nc3"];
    assert_eq!(
        later_moves(&trainer),
        [&giuoco[..], &fried_liver, &polerio, &philidor].concat()
    );

    trainer.set_amount(Amount::More).unwrap();
    assert_eq!(
        later_moves(&trainer),
        [&giuoco[2..], &fried_liver[2..], &polerio].concat()
    );
    trainer.set_amount(Amount::Everything).unwrap();
    assert!(later_moves(&trainer).is_empty());

    // What is learned is never a later move.
    learn(&mut trainer, "italian-fried-liver");
    trainer.set_amount(Amount::ALittle).unwrap();
    assert_eq!(
        later_moves(&trainer),
        [&giuoco[..], &polerio, &philidor].concat()
    );
}

#[test]
fn the_guide_tells_which_lines_are_learned_due_and_have_a_rest() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    let marks = |trainer: &Trainer, id: &str| {
        let lines = trainer.guide("italian-game").unwrap().lines;
        let line: LineGuide = lines.into_iter().find(|line| line.id == id).unwrap();
        (line.learned, line.due, line.has_rest)
    };
    let (fried_liver, polerio) = ("italian-fried-liver", "italian-polerio");
    assert_eq!(marks(&trainer, fried_liver), (false, false, false));

    learn(&mut trainer, fried_liver);
    assert_eq!(marks(&trainer, fried_liver), (true, false, false));
    assert_eq!(marks(&trainer, polerio), (true, false, false), "equal");
    calendar.advance(1);
    assert_eq!(marks(&trainer, fried_liver), (true, true, false));
    assert_eq!(marks(&trainer, polerio), (true, true, false));

    trainer.set_amount(Amount::Everything).unwrap();
    assert_eq!(marks(&trainer, fried_liver), (true, true, true));
    assert_eq!(marks(&trainer, polerio), (false, false, false));
    learn(&mut trainer, fried_liver);
    assert_eq!(marks(&trainer, fried_liver), (true, false, false));
}
