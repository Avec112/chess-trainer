//! Picks positions where the player tells what taking a piece leads to.

use std::io::{self, BufRead};

use cozy_chess::{Board, Square};
use trainer::{ExchangeTask, Outcome};

use crate::{HEADER, Puzzle, invalid, play};

const MOST_ATTACKERS: u32 = 3;

/// The tasks with one number of Attackers and one answer.
struct Group {
    attackers: u32,
    outcome: Outcome,
    rows: Vec<String>,
    /// How many where it is enough to count.
    counting_is_right: usize,
}

/// Picks `each` tasks for each number of Attackers and each answer, written as
/// `id,fen,square`. In at least a third of each, counting alone gives the wrong
/// answer. Fails if there are too few.
pub fn pick_exchanges(csv: impl BufRead, each: usize) -> io::Result<Vec<String>> {
    let most_by_counting = each - each.div_ceil(3);
    let mut groups: Vec<_> = (1..=MOST_ATTACKERS)
        .flat_map(|attackers| {
            [Outcome::Win, Outcome::Even, Outcome::Lose].map(|outcome| Group {
                attackers,
                outcome,
                rows: vec![],
                counting_is_right: 0,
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
            let Some(task) = ExchangeTask::read(puzzle.id, &fen, &square.to_string()) else {
                continue;
            };
            let by_counting = task.counting_is_right();
            let room = groups.iter_mut().find(|group| {
                (group.attackers, group.outcome) == (task.attackers, task.outcome)
                    && group.rows.len() < each
                    && (!by_counting || group.counting_is_right < most_by_counting)
            });
            if let Some(group) = room {
                group.rows.push(format!("{},{fen},{square}", puzzle.id));
                group.counting_is_right += usize::from(by_counting);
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
