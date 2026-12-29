mod common;

use common::{
    SHIPPED_OPENINGS, environment, learn, opening, play_from_memory, trainer, trainer_with,
    trainer_with_frequencies,
};
use trainer::{Content, Environment, Mode, MoveOutcome, SessionView, Trainer, TrainerError, Turn};

const ITALIAN: &str = "italian-game";
const PHILIDOR: &str = "italian-philidor";
const POLERIO: &str = "italian-polerio";

/// Without frequencies, so that only Wrong Moves make a Line more likely.
fn trainer_with_learned(seed: u64, lines: &[&str]) -> Trainer {
    let environment = Environment {
        seed,
        ..environment(":memory:")
    };
    let mut trainer = Trainer::with_content(
        environment,
        Content {
            openings: SHIPPED_OPENINGS,
            ..Content::default()
        },
    )
    .unwrap();
    for line in lines {
        learn(&mut trainer, line);
    }
    trainer
}

fn practise(trainer: &mut Trainer, opening: &str) -> Vec<SessionView> {
    let started = trainer.start_opening_practice(opening).unwrap();
    play_from_memory(trainer, started)
}

/// The Lines chosen in `times` rounds of Practice.
fn chosen_lines(trainer: &mut Trainer, times: usize) -> Vec<String> {
    chosen_lines_in(ITALIAN, trainer, times)
}

fn chosen_lines_in(opening: &str, trainer: &mut Trainer, times: usize) -> Vec<String> {
    (0..times)
        .map(|_| practise(trainer, opening).pop().unwrap().line.unwrap())
        .collect()
}

fn count(lines: &[String], line: &str) -> usize {
    lines.iter().filter(|chosen| *chosen == line).count()
}

#[test]
fn only_learned_lines_are_chosen() {
    let mut trainer = trainer_with_learned(1, &[PHILIDOR, POLERIO, "ruy-lopez-berlin"]);
    let chosen = chosen_lines(&mut trainer, 60);

    assert_eq!(count(&chosen, PHILIDOR) + count(&chosen, POLERIO), 60);
    assert!(count(&chosen, PHILIDOR) > 15, "{chosen:?}");
    assert!(count(&chosen, POLERIO) > 15, "{chosen:?}");
}

#[test]
fn the_seed_decides_the_choices() {
    let choices = |seed| chosen_lines(&mut trainer_with_learned(seed, &[PHILIDOR, POLERIO]), 20);

    assert_eq!(choices(1), choices(1));
    assert_ne!(choices(1), choices(2));
}

#[test]
fn lines_with_more_wrong_moves_are_chosen_more_often() {
    let mut trainer = trainer_with_learned(1, &[PHILIDOR, POLERIO]);
    trainer.start_practice(PHILIDOR).unwrap();
    for _ in 0..4 {
        trainer.play_move("a2", "a3").unwrap();
    }
    let chosen = chosen_lines(&mut trainer, 120);

    // Five times as likely, so about 100 of 120.
    assert!((85..=112).contains(&count(&chosen, PHILIDOR)), "{chosen:?}");
    assert!(count(&chosen, POLERIO) > 0, "{chosen:?}");
}

/// A Trainer where the Lines `open` and `sicilian` are learned, and opponents
/// at Beginner answer 1. e4 with these moves in 1000 games.
fn trainer_with_replies(moves: &str) -> Trainer {
    let file = opening("white", &[("open", "e4 e5 Nf3"), ("sicilian", "e4 c5 Nf3")]);
    let frequencies =
        format!("[positions.e4]\nbeginner = {{ games = 1000, moves = {{ {moves} }} }}");
    let mut trainer = trainer_with_frequencies(&[&file], &frequencies);
    learn(&mut trainer, "open");
    learn(&mut trainer, "sicilian");
    trainer
}

#[test]
fn common_lines_are_chosen_more_often() {
    let mut trainer = trainer_with_replies("e5 = 900, c5 = 100");
    let chosen = chosen_lines_in("e4 e5 Nf3", &mut trainer, 120);

    // The factors are 5 and 1, so about 100 of 120.
    assert!((85..=112).contains(&count(&chosen, "open")), "{chosen:?}");
    assert!(count(&chosen, "sicilian") > 0, "{chosen:?}");
}

/// Too few games reach the end of a rare Line, so its last replies have no
/// numbers. Those of a common Line must not count against it.
#[test]
fn only_replies_that_set_lines_apart_make_a_line_common() {
    let file = opening(
        "white",
        &[
            ("open", "e4 e5 Nf3 Nc6 Bc4"),
            ("sicilian", "e4 c5 Nf3 d6 d4"),
        ],
    );
    let frequencies = "
        [positions.e4]
        beginner = { games = 1000, moves = { e5 = 900, c5 = 100 } }
        [positions.\"e4 e5 Nf3\"]
        beginner = { games = 900, moves = { Nc6 = 90 } }
        [positions.\"e4 c5 Nf3\"]
        beginner = { games = 99, moves = { d6 = 10 } }";
    let mut trainer = trainer_with_frequencies(&[&file], frequencies);
    learn(&mut trainer, "open");
    learn(&mut trainer, "sicilian");
    let chosen = chosen_lines_in("e4 e5 Nf3 Nc6 Bc4", &mut trainer, 120);

    // The factors are 5 and 1, so about 100 of 120.
    assert!((85..=112).contains(&count(&chosen, "open")), "{chosen:?}");
}

#[test]
fn a_very_rare_line_is_still_chosen() {
    let mut trainer = trainer_with_replies("e5 = 900, c5 = 1");
    let chosen = chosen_lines_in("e4 e5 Nf3", &mut trainer, 120);
    assert!(count(&chosen, "sicilian") > 0, "{chosen:?}");
}

#[test]
fn lines_that_nobody_plays_are_equally_likely() {
    let mut trainer = trainer_with_replies("e5 = 0, c5 = 0, d5 = 1000");
    let chosen = chosen_lines_in("e4 e5 Nf3", &mut trainer, 60);
    assert!(count(&chosen, "open") > 15, "{chosen:?}");
    assert!(count(&chosen, "sicilian") > 15, "{chosen:?}");
}

#[test]
fn a_line_without_numbers_is_not_held_back() {
    let mut trainer = trainer_with_replies("e5 = 100");
    let chosen = chosen_lines_in("e4 e5 Nf3", &mut trainer, 120);
    assert!(count(&chosen, "sicilian") > 60, "{chosen:?}");
}

#[test]
fn the_line_is_not_revealed_until_it_is_complete() {
    let mut trainer = trainer_with_learned(1, &[PHILIDOR]);
    let mut views = practise(&mut trainer, ITALIAN);
    let last = views.pop().unwrap();

    assert_eq!(last.turn, Turn::Complete);
    assert_eq!(last.line.as_deref(), Some(PHILIDOR));
    for view in views {
        assert_eq!(view.mode, Mode::Practice);
        assert_eq!((view.line, view.next_move), (None, None));
    }
}

#[test]
fn wrong_moves_and_hints_do_not_reveal_the_line() {
    let mut trainer = trainer_with_learned(1, &[PHILIDOR]);
    trainer.start_opening_practice(ITALIAN).unwrap();
    for _ in 0..4 {
        let view = trainer.play_move("a2", "a3").unwrap().session;
        assert_eq!(view.line, None);
    }
}

#[test]
fn a_line_the_player_chose_is_never_hidden() {
    let mut trainer = trainer_with_learned(1, &[PHILIDOR]);

    let view = trainer.start_practice(PHILIDOR).unwrap();
    assert_eq!(view.line.as_deref(), Some(PHILIDOR));
    let view = trainer.start_learning(POLERIO).unwrap();
    assert_eq!(view.line.as_deref(), Some(POLERIO));
}

#[test]
fn an_opening_without_learned_lines_starts_learn_with_its_first_line() {
    let mut trainer = trainer_with_learned(1, &["ruy-lopez-berlin"]);
    let view = trainer.start_opening_practice(ITALIAN).unwrap();

    assert_eq!(view.mode, Mode::Learn);
    assert_eq!(view.line.as_deref(), Some("italian-giuoco-pianissimo"));
}

#[test]
fn practising_an_unknown_opening_is_an_error() {
    assert!(matches!(
        trainer().start_opening_practice("nope").err(),
        Some(TrainerError::UnknownOpening(_))
    ));
}

/// Plays a Wrong Move and returns the names of the Openings where it is correct.
fn play_wrong_move(trainer: &mut Trainer, from: &str, to: &str) -> Vec<String> {
    match trainer.play_move(from, to).unwrap().outcome {
        MoveOutcome::WrongMove { other_openings, .. } => other_openings,
        outcome => panic!("expected a wrong move, got {outcome:?}"),
    }
}

#[test]
fn a_wrong_move_that_belongs_to_another_opening_names_it() {
    let mut trainer = trainer_with_learned(1, &["italian-fried-liver"]);
    trainer.start_opening_practice(ITALIAN).unwrap();
    for (from, to) in [("e2", "e4"), ("g1", "f3")] {
        trainer.play_move(from, to).unwrap();
        trainer.play_opponent_move().unwrap();
    }

    assert_eq!(play_wrong_move(&mut trainer, "f1", "b5"), ["Ruy Lopez"]);
    assert!(play_wrong_move(&mut trainer, "a2", "a3").is_empty());
}

#[test]
fn every_opening_the_move_belongs_to_is_named() {
    let mut trainer = trainer_with_learned(1, &[PHILIDOR]);
    trainer.start_practice(PHILIDOR).unwrap();

    assert_eq!(
        play_wrong_move(&mut trainer, "d2", "d4"),
        [
            "Queen's Gambit",
            "London System",
            "Jobava London System",
            "Stonewall Attack",
            "Other Replies to 1. d4"
        ]
    );
}

/// Black chooses the Englund Gambit, so 1. d4 does not belong to it, but what
/// White plays against it does.
#[test]
fn an_opening_the_opponent_chooses_is_named_once_it_is_chosen() {
    let ours = opening("white", &[("ours", "d4 e5 e3")]);
    let other = opening("white", &[("other", "d4 e5 dxe5")])
        .replace("Test", "Other")
        .replace("shows = 1", "shows = 2");
    let first = opening("white", &[("first", "e4")]);
    let mut trainer = trainer_with(&[&first, &ours, &other]).unwrap();
    learn(&mut trainer, "first");
    trainer.start_practice("first").unwrap();
    assert_eq!(play_wrong_move(&mut trainer, "d2", "d4"), ["Test"]);

    learn(&mut trainer, "ours");
    trainer.start_practice("ours").unwrap();
    trainer.play_move("d2", "d4").unwrap();
    trainer.play_opponent_move().unwrap();
    assert_eq!(play_wrong_move(&mut trainer, "d4", "e5"), ["Other"]);
}

#[test]
fn a_move_that_belongs_to_another_opening_still_counts_as_wrong() {
    let mut trainer = trainer_with_learned(1, &[PHILIDOR]);
    trainer.start_opening_practice(ITALIAN).unwrap();
    play_wrong_move(&mut trainer, "d2", "d4");
    let view = trainer.play_move("d2", "d4").unwrap().session;

    assert_eq!(view.wrong_moves, 2);
    assert_eq!(view.highlight.as_deref(), Some("e2"));
    assert_eq!(trainer.wrong_moves(PHILIDOR).unwrap(), 2);
}

#[test]
fn another_opening_is_recognised_when_it_reaches_the_position_by_other_moves() {
    let ours = opening("white", &[("ours", "d4 Nf6 c4 e6 Nc3")]);
    let other = opening("white", &[("other", "c4 e6 d4 Nf6 Nf3")]).replace("Test", "Other");
    let mut trainer = trainer_with(&[&ours, &other]).unwrap();
    learn(&mut trainer, "ours");
    trainer.start_practice("ours").unwrap();
    for (from, to) in [("d2", "d4"), ("c2", "c4")] {
        trainer.play_move(from, to).unwrap();
        trainer.play_opponent_move().unwrap();
    }

    assert_eq!(play_wrong_move(&mut trainer, "g1", "f3"), ["Other"]);
}

#[test]
fn an_opening_for_the_other_side_is_not_named() {
    let mut trainer = trainer_with_learned(1, &["caro-kann-advance"]);
    trainer.start_practice("caro-kann-advance").unwrap();
    trainer.play_opponent_move().unwrap();

    // Black plays e5 in White's Italian Game and Ruy Lopez too.
    assert_eq!(
        play_wrong_move(&mut trainer, "e7", "e5"),
        ["King's Pawn Game (1...e5)"]
    );
}

#[test]
fn only_the_learned_part_of_a_line_makes_it_common() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let start = "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5";
    let (rare, common) = (format!("{start} Bc5 Nxf7"), format!("{start} d5 exd5"));
    let frequencies = format!(
        "[positions.e4]
        beginner = {{ games = 1000, moves = {{ e5 = 400, c5 = 400 }} }}
        [positions.\"{start}\"]
        beginner = {{ games = 1000, moves = {{ Bc5 = 1, d5 = 900 }} }}"
    );
    let open = |lines: &[(&str, &str)]| {
        let content = Content {
            openings: &[&opening("white", lines)],
            frequencies: Some(&frequencies),
            ..Content::default()
        };
        Trainer::with_content(environment(&database), content).unwrap()
    };
    let sicilian = ("sicilian", "e4 c5 Nf3");
    let mut before = open(&[("rare-end", start), sicilian]);
    learn(&mut before, "rare-end");
    learn(&mut before, "sicilian");
    drop(before);

    // The Line has become longer, but the player has not learned the rest.
    let mut trainer = open(&[("rare-end", &rare), ("common-end", &common), sicilian]);
    let chosen = chosen_lines_in(&rare, &mut trainer, 120);
    assert!(count(&chosen, "rare-end") > 40, "{chosen:?}");
}
