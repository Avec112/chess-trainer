//! Picks the tasks for the page Attack and defend from the Lichess puzzle
//! database. README.md tells how to use it.

use std::{error::Error, io};

/// The tasks for each number of Attackers and each answer.
const EACH: usize = 11;

fn main() -> Result<(), Box<dyn Error>> {
    for row in make_packs::pick_exchanges(io::stdin().lock(), EACH)? {
        println!("{row}");
    }
    Ok(())
}
