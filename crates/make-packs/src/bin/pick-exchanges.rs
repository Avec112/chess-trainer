//! Picks the tasks for the page Attack and defend from the Lichess puzzle
//! database. README.md tells how to use it.

use std::{env, error::Error, io, process::ExitCode};

use make_packs::{pick_exchanges, pick_trades};

/// The tasks for each number of Attackers and each answer.
const EACH: usize = 11;
/// The trades for each answer, and how many of them have the same kinds of pieces.
const TRADES: usize = 18;
const ALIKE: usize = 3;

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let puzzles = io::stdin().lock();
    let rows = match env::args().nth(1).as_deref() {
        Some("exchanges") => pick_exchanges(puzzles, EACH)?,
        Some("trades") => pick_trades(puzzles, TRADES, ALIKE)?,
        _ => {
            eprintln!("Usage: zstd -dc <puzzles> | pick-exchanges exchanges|trades");
            return Ok(ExitCode::FAILURE);
        }
    };
    for row in rows {
        println!("{row}");
    }
    Ok(ExitCode::SUCCESS)
}
