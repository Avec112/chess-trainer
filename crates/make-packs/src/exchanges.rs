//! Picks positions where the player tells what taking a piece leads to.

use std::io::{self, BufRead};

use cozy_chess::{Board, Square};
use trainer::{ExchangeTask, Outcome};

use crate::{HEADER, Puzzle, invalid, play};

const MOST_ATTACKERS: usize = 3;

/// The tasks with one number of Attackers and one answer.
struct Group {
    attackers: usize,
    outcome: Outcome,
    rows: Vec<String>,
}

/// Picks `each` tasks for each number of Attackers and each answer, written as
/// `id,fen,square`. In all of them, counting gives the right answer. Fails if
/// there are too few.
pub fn pick_exchanges(csv: impl BufRead, each: usize) -> io::Result<Vec<String>> {
    let mut groups: Vec<_> = (1..=MOST_ATTACKERS)
        .flat_map(|attackers| {
            [Outcome::Win, Outcome::Even, Outcome::Lose].map(|outcome| Group {
                attackers,
                outcome,
                rows: vec![],
            })
        })
        .collect();
    for (index, line) in csv.lines().enumerate() {
        let line = line?;
        if index == 0 {
            if !line.starts_with(HEADER) {
                return Err(invalid(format!("Unknown columns: {line}")));
            }
            continue;
        }
        let puzzle = Puzzle::read(&line)
            .ok_or_else(|| invalid(format!("Line {} is not a puzzle: {line}", index + 1)))?;
        let Some(fen) = position(&puzzle) else {
            continue;
        };
        // One from each puzzle, so that no position is used twice.
        for square in Square::ALL {
            let task = ExchangeTask::read(puzzle.id, &fen, &square.to_string());
            let Some(task) = task.filter(ExchangeTask::is_for_counting) else {
                continue;
            };
            let room = groups.iter_mut().find(|group| {
                (group.attackers, group.outcome) == (task.attackers.len(), task.outcome)
                    && group.rows.len() < each
            });
            if let Some(group) = room {
                group.rows.push(format!("{},{fen},{square}", puzzle.id));
                break;
            }
        }
        if groups.iter().all(|group| group.rows.len() == each) {
            return Ok(groups.into_iter().flat_map(|group| group.rows).collect());
        }
    }
    let found: Vec<_> = groups
        .iter()
        .map(|it| format!("{} {:?}: {}", it.attackers, it.outcome, it.rows.len()))
        .collect();
    Err(invalid(format!("Too few tasks: {}", found.join(", "))))
}

/// The position the player would get, in FEN.
fn position(puzzle: &Puzzle) -> Option<String> {
    let (last, _) = puzzle.moves.split_once(' ')?;
    let before = Board::from_fen(puzzle.fen, false).ok()?;
    Some(play(&before, last)?.to_string())
}
