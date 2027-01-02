//! The tasks on the page Attack and defend.

mod common;

use std::collections::HashSet;

use common::trainer_with;
use trainer::{Environment, ExchangeTask, Outcome, Trainer};

fn shipped() -> Trainer {
    Trainer::open(Environment {
        clock: Box::new(jiff::Zoned::now),
        seed: 1,
        database: ":memory:".into(),
    })
    .unwrap()
}

/// Every task, by asking for so many rounds that all have been given.
fn all_tasks() -> Vec<ExchangeTask> {
    let mut trainer = shipped();
    let mut seen = HashSet::new();
    let mut all = vec![];
    for _ in 0..40 {
        let round = trainer.exchange_tasks();
        all.extend(round.into_iter().filter(|it| seen.insert(it.id.clone())));
    }
    all
}

#[test]
fn there_are_as_many_of_each_answer() {
    let all = all_tasks();
    assert_eq!(all.len(), 99);
    for outcome in [Outcome::Win, Outcome::Even, Outcome::Lose] {
        for attackers in 1..=3 {
            let alike =
                |it: &&ExchangeTask| (it.outcome, it.attackers.len()) == (outcome, attackers);
            assert_eq!(all.iter().filter(alike).count(), 11, "{outcome:?}");
        }
    }
    assert!(all.iter().all(ExchangeTask::is_for_counting));
}

#[test]
fn every_task_has_the_answer_its_captures_give() {
    for task in all_tasks() {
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
    assert_eq!(attackers, [1, 1, 1, 1, 2, 2, 2, 3, 3, 3]);
    let mut seen: HashSet<_> = round.into_iter().map(|it| it.id).collect();
    for _ in 0..7 {
        for task in trainer.exchange_tasks() {
            assert!(seen.insert(task.id.clone()), "{} came again", task.id);
        }
    }
}

#[test]
fn the_examples_are_one_piece_for_another() {
    let trainer = shipped();
    let examples = trainer.exchange_examples().iter();
    let outcomes: Vec<_> = examples.map(|it| it.outcome).collect();
    assert_eq!(outcomes, [Outcome::Even, Outcome::Win, Outcome::Lose]);
    for it in trainer.exchange_examples() {
        assert_eq!((it.attackers.len(), it.defenders.len()), (1, 1));
    }
}

#[test]
fn without_content_there_is_nothing() {
    let mut trainer = trainer_with(&[]).unwrap();
    assert!(trainer.exchange_tasks().is_empty());
    assert!(trainer.exchange_examples().is_empty());
}
