//! Reads the Lichess puzzle database and writes the exercises that ship in the
//! app and the packs to fetch. README.md tells when and how to use it.

use std::{env, error::Error, fs, io, path::Path, process::ExitCode, thread};

use make_packs::{Engine, Exercise, Motif, pick};

/// The exercises for each Motif and Level that ship in the app.
const IN_APP: usize = 20;
const IN_PACK: usize = 1000;
/// The most packs for each Motif and Level. More than anyone will train.
const MOST_PACKS: usize = 10;
const MOST: usize = IN_APP + MOST_PACKS * IN_PACK;
/// How many tactics to pick for `MOST` to be left. The engine leaves out up to a
/// tenth of them, with some room to spare.
const TACTICS: usize = 12_000;

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let mut arguments = env::args().skip(1);
    let (Some(app), Some(packs), Some(engine), None) = (
        arguments.next(),
        arguments.next(),
        arguments.next(),
        arguments.next(),
    ) else {
        eprintln!(
            "Usage: zstd -dc <puzzles> | make-packs <folder for the app> <folder for packs> <Stockfish>"
        );
        return Ok(ExitCode::FAILURE);
    };
    let (app, packs) = (Path::new(&app), Path::new(&packs));
    let picked = pick(io::stdin().lock(), |motif| match motif {
        Motif::MateInOne | Motif::MateInTwo | Motif::DefendAgainstMate => MOST,
        _ => TACTICS,
    })?;
    fs::create_dir_all(app)?;
    fs::create_dir_all(packs)?;
    for group in picked {
        let name = format!("{}-{}", group.motif.name(), group.level.name());
        let mut exercises = without_rejected(group.motif, group.exercises, &engine)?;
        exercises.truncate(MOST);
        eprintln!("{name}: {}", exercises.len());
        let (in_app, to_fetch) = exercises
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

/// Leaves out the exercises where the engine does not accept the solution.
fn without_rejected(
    motif: Motif,
    exercises: Vec<Exercise>,
    engine: &str,
) -> io::Result<Vec<Exercise>> {
    if !exercises.iter().any(|exercise| exercise.needs_engine) {
        return Ok(exercises);
    }
    let judge = |part: &[Exercise]| -> io::Result<Vec<Exercise>> {
        let mut engine = Engine::start(engine)?;
        let mut kept = vec![];
        for exercise in part {
            if !exercise.needs_engine || engine.accepts(motif, exercise)? {
                kept.push(exercise.clone());
            }
        }
        Ok(kept)
    };
    // Half of the computer is left for other work.
    let engines = thread::available_parallelism()?.get().div_ceil(2);
    let parts = exercises.chunks(exercises.len().div_ceil(engines));
    let kept: io::Result<Vec<_>> = thread::scope(|scope| {
        let running: Vec<_> = parts.map(|part| scope.spawn(move || judge(part))).collect();
        running
            .into_iter()
            .map(|part| part.join().expect("no part panics"))
            .collect()
    });
    Ok(kept?.concat())
}

fn rows(exercises: &[Exercise]) -> String {
    exercises
        .iter()
        .map(|exercise| format!("{exercise}\n"))
        .collect()
}
