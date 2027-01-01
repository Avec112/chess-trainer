mod common;

use std::collections::BTreeSet;

use common::{opening, trainer_with};
use trainer::{JudgedLine, Level, Score, Trainer, Unjudged};

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";
const MOVES: [&str; 5] = ["e2e4", "d2d4", "g1f3", "c2c4", "b1c3"];
const CHOICES: usize = 3000;

fn trainer(level: Level) -> Trainer {
    let mut trainer = trainer_with(&[&opening("white", &[("a", "e4")])]).unwrap();
    trainer.set_level(level).unwrap();
    trainer
}

fn start() -> Unjudged {
    trainer::play_on(START, &[]).unwrap().1.unwrap()
}

fn lines(scores: &[Score]) -> Vec<JudgedLine> {
    let lines = MOVES.iter().zip(scores);
    let line = lines.map(|(&uci, &score)| JudgedLine {
        score,
        moves: vec![uci.to_owned()],
    });
    line.collect()
}

/// The moves that are played when the same choice is made many times.
fn played(level: Level, scores: &[Score]) -> BTreeSet<String> {
    let (mut trainer, start, lines) = (trainer(level), start(), lines(scores));
    let choices = (0..CHOICES).map(|_| {
        let considered = trainer.opponent_moves(&start, &lines).unwrap().unwrap();
        considered.moves[considered.plays].uci.clone()
    });
    choices.collect()
}

fn first(count: usize) -> BTreeSet<String> {
    MOVES[..count].iter().map(|&uci| uci.to_owned()).collect()
}

#[test]
fn how_much_worse_follows_the_level() {
    let scores = [0, -50, -100, -150, -200].map(Score::Pawns);
    for (level, count) in [
        (Level::Experienced, 2),
        (Level::Improving, 3),
        (Level::Beginner, 4),
    ] {
        assert_eq!(played(level, &scores), first(count), "{level:?}");
    }
}

#[test]
fn a_much_worse_move_is_rare() {
    let scores = [0, -4, -26, -88].map(Score::Pawns);
    let (mut trainer, start, lines) = (trainer(Level::Beginner), start(), lines(&scores));
    let mut times = [0; 4];
    for _ in 0..CHOICES {
        let considered = trainer.opponent_moves(&start, &lines).unwrap().unwrap();
        let played = &considered.moves[considered.plays].uci;
        times[MOVES.iter().position(|uci| uci == played).unwrap()] += 1;
    }
    assert!(
        times.is_sorted_by(|better, worse| better > worse),
        "{times:?}"
    );
    assert!(times[3] > 0 && times[3] * 10 < times[0], "{times:?}");
}

#[test]
fn at_most_three_are_considered() {
    let scores = [Score::Pawns(20); 5];
    let (mut trainer, start, lines) = (trainer(Level::Beginner), start(), lines(&scores));
    for _ in 0..CHOICES {
        let considered = trainer.opponent_moves(&start, &lines).unwrap().unwrap();
        let places = considered.moves.iter().map(|considered| {
            let mut moves = MOVES.iter();
            moves.position(|&uci| uci == considered.uci).unwrap()
        });
        let places: Vec<_> = places.collect();
        assert_eq!(places.len(), 3);
        assert!(places.is_sorted_by(|one, next| one < next), "{places:?}");
    }
    assert_eq!(played(Level::Beginner, &scores), first(5));
}

#[test]
fn the_quickest_mate_is_played() {
    let scores = [
        Score::Mate(1),
        Score::Mate(1),
        Score::Mate(2),
        Score::Pawns(900),
    ];
    assert_eq!(played(Level::Beginner, &scores), first(2));
}

#[test]
fn a_pawn_becomes_the_best_piece_only() {
    let start = trainer::play_on("8/4P1k1/8/8/8/3K4/8/8 w - - 0 1", &[]);
    let start = start.unwrap().1.unwrap();
    let line = |uci: &str, score| JudgedLine {
        score: Score::Pawns(score),
        moves: vec![uci.to_owned()],
    };
    let lines = [line("e7e8q", 487), line("e7e8r", 455), line("d3e4", 450)];
    let mut trainer = trainer(Level::Beginner);
    let considered = trainer.opponent_moves(&start, &lines).unwrap().unwrap();
    let moves: Vec<_> = considered.moves.iter().map(|it| it.uci.as_str()).collect();
    assert_eq!(moves, ["e7e8q", "d3e4"]);
}

#[test]
fn it_is_not_mated_when_it_can_avoid_it() {
    let scores = [Score::Pawns(-900), Score::Mate(-3)];
    assert_eq!(played(Level::Beginner, &scores), first(1));
}

#[test]
fn it_moves_when_every_move_loses() {
    let scores = [Score::Mate(-1); 2];
    assert_eq!(played(Level::Experienced, &scores), first(2));
}

#[test]
fn an_illegal_line_is_left_out() {
    let (mut trainer, start) = (trainer(Level::Beginner), start());
    let illegal = |moves: &[&str]| JudgedLine {
        score: Score::Pawns(30),
        moves: moves.iter().map(|&uci| uci.to_owned()).collect(),
    };
    let broken = [illegal(&["e2e5"]), illegal(&[])];
    assert_eq!(trainer.opponent_moves(&start, &broken).unwrap(), None);
    assert_eq!(trainer.opponent_moves(&start, &[]).unwrap(), None);

    let lines = [&broken[..], &lines(&[Score::Pawns(0)])].concat();
    let considered = trainer.opponent_moves(&start, &lines).unwrap().unwrap();
    assert_eq!(considered.moves.len(), 1);
    assert_eq!(considered.moves[0].shown.san, "e4");
}

fn chances(all: &[(&str, f64)]) -> Vec<(String, f64)> {
    all.iter()
        .map(|&(uci, chance)| (uci.to_owned(), chance))
        .collect()
}

#[test]
fn people_are_followed_by_how_likely_they_are_to_play_a_move() {
    let (mut trainer, start) = (trainer(Level::Beginner), start());
    let all = chances(&[
        ("g2g4", 0.02),
        ("e2e4", 0.5),
        ("g1f3", 0.1),
        ("d2d4", 0.3),
        ("c2c4", 0.08),
        // Not legal.
        ("e2e5", 0.9),
    ]);
    let mut times = [0; 5];
    let order = ["e2e4", "d2d4", "g1f3", "c2c4", "g2g4"];
    for _ in 0..CHOICES {
        let considered = trainer.opponent_moves_like_people(&start, &all).unwrap();
        let shown: Vec<_> = considered.moves.iter().map(|it| it.uci.as_str()).collect();
        let played = shown[considered.plays];
        times[order.iter().position(|uci| *uci == played).unwrap()] += 1;
        // The most likely, and the one that is played.
        let expected = match played {
            "e2e4" | "d2d4" | "g1f3" => vec!["e2e4", "d2d4", "g1f3"],
            other => vec!["e2e4", "d2d4", other],
        };
        assert_eq!(shown, expected);
    }
    let expected = [50.0, 30.0, 10.0, 8.0, 2.0];
    for (times, expected) in times.into_iter().zip(expected) {
        let percent = f64::from(times) * 100.0 / CHOICES as f64;
        assert!((percent - expected).abs() < 4.0, "{percent} {expected}");
    }
}

#[test]
fn what_people_hardly_play_is_not_shown() {
    let (mut trainer, start) = (trainer(Level::Beginner), start());
    let all = chances(&[("e2e4", 1.0), ("d2d4", 0.04), ("a2a3", 0.0)]);
    let only = |considered: trainer::Considered| considered.moves.len() == 1;
    let choices = (0..50).map(|_| trainer.opponent_moves_like_people(&start, &all).unwrap());
    assert!(choices.filter(|it| it.plays == 0).any(only));
    for none in [chances(&[]), chances(&[("e2e5", 1.0)])] {
        assert_eq!(trainer.opponent_moves_like_people(&start, &none), None);
    }
}
