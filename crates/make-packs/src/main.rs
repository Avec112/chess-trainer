//! Reads the Lichess puzzle database and writes the exercises that ship in the
//! app and the packs to fetch. README.md tells when and how to use it.

use std::{env, error::Error, fs, io, path::Path, process::ExitCode};

use make_packs::{Exercise, pick};

/// The exercises for each Motif and Level that ship in the app.
const IN_APP: usize = 20;
const IN_PACK: usize = 1000;
/// The most packs for each Motif and Level. More than anyone will train.
const MOST_PACKS: usize = 10;

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    let (Some(app), Some(packs), None) = (arguments.next(), arguments.next(), arguments.next())
    else {
        eprintln!("Usage: zstd -dc <puzzles> | make-packs <folder for the app> <folder for packs>");
        return Ok(ExitCode::FAILURE);
    };
    let (app, packs) = (Path::new(&app), Path::new(&packs));
    let picked = pick(io::stdin().lock(), IN_APP + MOST_PACKS * IN_PACK)?;
    fs::create_dir_all(app)?;
    fs::create_dir_all(packs)?;
    for group in picked {
        let name = format!("{}-{}", group.motif.name(), group.level.name());
        eprintln!("{name}: {}", group.exercises.len());
        let (in_app, to_fetch) = group
            .exercises
            .split_at_checked(IN_APP)
            .ok_or_else(|| format!("{name} has fewer than {IN_APP} exercises"))?;
        fs::write(app.join(format!("{name}.csv")), rows(in_app))?;
        for (index, pack) in to_fetch.chunks(IN_PACK).enumerate() {
            let file = format!("{name}-{}.csv", index + 1);
            fs::write(packs.join(file), rows(pack))?;
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn rows(exercises: &[Exercise]) -> String {
    exercises
        .iter()
        .map(|exercise| format!("{exercise}\n"))
        .collect()
}
