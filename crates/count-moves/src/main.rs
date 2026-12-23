//! Reads a Lichess dump and writes `content/frequencies.toml`. README.md tells
//! when and how to use it.

use std::{env, error::Error, io, process::ExitCode};

use trainer::{Environment, Trainer};

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    let (Some(source), None) = (arguments.next(), arguments.next()) else {
        eprintln!("Usage: zstd -dc <dump> | count-moves \"<source of the games>\"");
        return Ok(ExitCode::FAILURE);
    };
    // Only for its Openings, so nothing here is saved.
    let trainer = Trainer::open(Environment {
        clock: Box::new(|| jiff::Zoned::now().date()),
        seed: 0,
        database: ":memory:".into(),
    })?;
    let openings: Vec<_> = trainer
        .openings()?
        .iter()
        .filter_map(|opening| trainer.opening(&opening.id).cloned())
        .collect();
    let counts = count_moves::count(io::stdin().lock(), &openings)?;
    print!("{}", counts.to_toml(&source));
    for opening in &openings {
        eprintln!("{}: common replies without a line", opening.name);
        for gap in counts.gaps(opening) {
            eprintln!("  {:5.1}%  {}", gap.percent, gap.moves);
        }
    }
    Ok(ExitCode::SUCCESS)
}
