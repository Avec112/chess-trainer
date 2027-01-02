//! The tasks on the page Attack and defend.

mod common;

use std::{cmp::Ordering, collections::HashSet};

use common::trainer_with;
use trainer::{Environment, ExchangeTask, Outcome, Side, Trainer};

fn shipped() -> Trainer {
    Trainer::open(Environment {
        clock: Box::new(jiff::Zoned::now),
        seed: 1,
        database: ":memory:".into(),
    })
    .unwrap()
}

/// Every task, by asking for so many rounds that all have been given.
fn all_of(next_round: fn(&mut Trainer) -> Vec<ExchangeTask>) -> Vec<ExchangeTask> {
    let mut trainer = shipped();
    let mut seen = HashSet::new();
    let mut all = vec![];
    for _ in 0..40 {
        let round = next_round(&mut trainer);
        all.extend(round.into_iter().filter(|it| seen.insert(it.id.clone())));
    }
    all
}

fn all_tasks() -> Vec<ExchangeTask> {
    all_of(Trainer::exchange_tasks)
}

/// The answer for the side that takes.
fn for_taker(task: &ExchangeTask) -> Outcome {
    match (task.attacks, task.outcome) {
        (false, Outcome::Win) => Outcome::Lose,
        (false, Outcome::Lose) => Outcome::Win,
        (_, outcome) => outcome,
    }
}

#[test]
fn there_are_as_many_of_each_answer() {
    let all = all_tasks();
    assert_eq!(all.len(), 99);
    for outcome in [Outcome::Win, Outcome::Even, Outcome::Lose] {
        for attackers in 1..=3 {
            let alike =
                |it: &&ExchangeTask| (for_taker(it), it.attackers.len()) == (outcome, attackers);
            assert_eq!(all.iter().filter(alike).count(), 11, "{outcome:?}");
        }
    }
    for it in all {
        let (attackers, defenders) = (it.attackers.len(), it.defenders.len());
        let counted = match attackers.cmp(&defenders) {
            Ordering::Greater => Outcome::Win,
            Ordering::Equal => Outcome::Even,
            Ordering::Less => Outcome::Lose,
        };
        assert_eq!(for_taker(&it), counted, "{}", it.id);
    }
}

#[test]
fn every_task_has_the_answer_its_captures_give() {
    for task in [all_tasks(), all_of(Trainer::trade_tasks)].concat() {
        let sum: i32 = task.exchange.steps.iter().map(|step| step.gain).sum();
        assert_eq!(sum, task.exchange.total, "{}", task.id);
        let outcome = match sum {
            1.. => Outcome::Win,
            0 => Outcome::Even,
            _ => Outcome::Lose,
        };
        assert_eq!(task.outcome, outcome, "{}", task.id);
        let taking = task.attackers.len() + task.defenders.len();
        let steps = task.exchange.steps.len();
        assert!(steps == taking || steps < taking && outcome != Outcome::Even);
        for step in &task.exchange.steps {
            assert_eq!(step.position.last_move.as_ref().unwrap().to, task.square);
        }
    }
}

#[test]
fn a_round_gets_harder_and_the_next_has_others() {
    let mut trainer = shipped();
    let round = trainer.exchange_tasks();
    let attackers: Vec<_> = round.iter().map(|it| it.attackers.len()).collect();
    assert_eq!(attackers, [1, 1, 2, 2, 3, 1, 1, 2, 3, 3]);
    let mut seen: HashSet<_> = round.into_iter().map(|it| it.id).collect();
    for _ in 0..7 {
        for task in trainer.exchange_tasks() {
            assert!(seen.insert(task.id.clone()), "{} came again", task.id);
        }
    }
}

#[test]
fn the_player_attacks_first_and_then_defends() {
    let mut trainer = shipped();
    for round in [trainer.exchange_tasks(), trainer.trade_tasks()] {
        let attacks: Vec<_> = round.iter().map(|it| it.attacks).collect();
        assert_eq!(attacks, [[true; 5], [false; 5]].concat());
        for task in round {
            let color = match task.side {
                Side::White => "w",
                Side::Black => "b",
            };
            let is_own = |square: &String| {
                let mut pieces = task.position.pieces.iter();
                let placed = pieces.find(|it| it.square == *square).unwrap();
                placed.piece.starts_with(color)
            };
            assert_eq!(is_own(&task.square), !task.attacks);
            assert!(task.attackers.iter().all(|it| is_own(it) == task.attacks));
            assert!(task.defenders.iter().all(|it| is_own(it) != task.attacks));
            // The first capture is good for the one who takes.
            assert_eq!(task.exchange.steps[0].gain > 0, task.attacks);
        }
    }
}

#[test]
fn a_trade_is_one_piece_for_another() {
    let all = all_of(Trainer::trade_tasks);
    assert_eq!(all.len(), 54);
    for outcome in [Outcome::Win, Outcome::Even, Outcome::Lose] {
        assert_eq!(all.iter().filter(|it| for_taker(it) == outcome).count(), 18);
    }
    for it in all {
        assert_eq!(it.exchange.steps.len(), 2, "{}", it.id);
    }
}

#[test]
fn without_content_there_is_nothing() {
    let mut trainer = trainer_with(&[]).unwrap();
    assert!(trainer.exchange_tasks().is_empty());
    assert!(trainer.trade_tasks().is_empty());
}
