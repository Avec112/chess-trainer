//! Judges positions from a Lichess dump, and reports how players and the
//! opponent do in them. README.md tells when and how to use it.

// The app's own, so that the opponent gets the moves it gets there.
#[allow(dead_code)]
#[path = "../../../src-tauri/src/engine.rs"]
mod engine;

use std::{
    env,
    error::Error,
    fs, io,
    path::Path,
    process::ExitCode,
    sync::atomic::{AtomicUsize, Ordering},
    thread,
};

use engine::{Engine, Line};
use fastrand::Rng;
use measure_opponent::{
    Judged, Measured, Moves, PER_LEVEL, Sampled, TO_TUNE, best, measure, opponent, played, random,
    sample,
};
use trainer::{Care, JudgedLine, Level, Score, Weakness};

/// How many positions the Engine searches to value all the moves in one.
const NODES: u32 = 1_000_000;
/// More than the legal moves in any position.
const EVERY_MOVE: u32 = 256;
/// The same dump gives the same sample.
const SEED: u64 = 1;

fn main() -> Result<ExitCode, Box<dyn Error>> {
    let arguments: Vec<_> = env::args().skip(1).collect();
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    match arguments[..] {
        ["judge", engine] => {
            let mut random = Rng::with_seed(SEED);
            let sampled = sample(io::stdin().lock(), PER_LEVEL, TO_TUNE, &mut random)?;
            eprintln!("{} positions to judge", sampled.len());
            for judged in judge_all(&sampled, Path::new(engine))? {
                println!("{judged}");
            }
        }
        ["report", file] => {
            let rows = fs::read_to_string(file)?;
            let judged: Result<Vec<Judged>, _> = rows.lines().map(str::parse).collect();
            report(&judged?);
        }
        _ => {
            eprintln!(
                "Usage: zstd -dc <dump> | measure-opponent judge <Stockfish> > <file>\n       \
                 measure-opponent report <file>"
            );
            return Ok(ExitCode::FAILURE);
        }
    }
    Ok(ExitCode::SUCCESS)
}

fn judge_all(sampled: &[Sampled], engine: &Path) -> io::Result<Vec<Judged>> {
    let next = AtomicUsize::new(0);
    let work = || -> io::Result<Vec<(usize, Judged)>> {
        let mut engine = Engine::start(engine, 1)?;
        let mut judged = vec![];
        loop {
            let index = next.fetch_add(1, Ordering::Relaxed);
            let Some(sampled) = sampled.get(index) else {
                return Ok(judged);
            };
            if index.is_multiple_of(500) {
                eprintln!("{index}");
            }
            judged.push((index, judge(&mut engine, sampled)?));
        }
    };
    // Half of the computer is left for other work.
    let engines = thread::available_parallelism()?.get().div_ceil(2);
    let judged: io::Result<Vec<_>> = thread::scope(|scope| {
        let running: Vec<_> = (0..engines).map(|_| scope.spawn(work)).collect();
        let parts = running.into_iter();
        parts
            .map(|part| part.join().expect("no part panics"))
            .collect()
    });
    let mut judged = judged?.concat();
    judged.sort_by_key(|(index, _)| *index);
    Ok(judged.into_iter().map(|(_, judged)| judged).collect())
}

fn judge(engine: &mut Engine, sampled: &Sampled) -> io::Result<Judged> {
    // Earlier positions must not change the answer.
    engine.new_game()?;
    let shallow = Care::Shallow;
    let shallow = engine.judge(&sampled.fen, shallow.nodes(), shallow.lines())?;
    engine.new_game()?;
    let moves = engine.judge(&sampled.fen, NODES, EVERY_MOVE)?;
    Ok(Judged {
        sampled: sampled.clone(),
        moves: moves.into_iter().map(first).collect(),
        shallow: shallow
            .into_iter()
            .map(first)
            .map(|(uci, score)| JudgedLine {
                score,
                moves: vec![uci],
            })
            .collect(),
    })
}

fn first(mut line: Line) -> (String, Score) {
    let score = match line.score {
        engine::Score::Pawns(hundredths) => Score::Pawns(hundredths),
        engine::Score::Mate(moves) => Score::Mate(moves),
    };
    (line.moves.swap_remove(0), score)
}

/// Writes a table for each Level, of the positions to tune on.
fn report(judged: &[Judged]) {
    let mut chooser = Rng::with_seed(SEED);
    for level in Level::ALL {
        let positions: Vec<_> = judged
            .iter()
            .filter(|judged| judged.sampled.level == level && judged.sampled.to_tune)
            .collect();
        if positions.is_empty() {
            continue;
        }
        println!("\n## {} ({} moves)\n", level.name(), positions.len());
        println!(
            "| | Loss | ≥ 5 | ≥ 10 | ≥ 20 | Gives a piece | Misses a piece | Misses mate in 1 | Allows mate in 1 | Same move |"
        );
        println!("|---|---|---|---|---|---|---|---|---|---|");
        let row = |name, plays: &mut dyn FnMut(&Judged) -> Moves| {
            let moves: Vec<_> = positions.iter().map(|judged| plays(judged)).collect();
            println!("| {name} |{}", cells(&measure(&positions, &moves)));
        };
        row("Players", &mut played);
        row("Opponent", &mut |judged| {
            opponent(judged, Weakness::of(level), &mut chooser)
        });
        row("Best move", &mut best);
        row("Random move", &mut random);
    }
}

fn cells(measured: &Measured) -> String {
    let Measured {
        loss,
        loses: [five, ten, twenty],
        gives_piece,
        misses_piece,
        misses_mate,
        allows_mate,
        same,
    } = *measured;
    let cells = [
        Some(loss),
        Some(five),
        Some(ten),
        Some(twenty),
        Some(gives_piece),
        Some(misses_piece),
        misses_mate,
        Some(allows_mate),
        Some(same),
    ];
    let cell = |average: Option<measure_opponent::Average>| match average {
        Some(it) => format!(" {:.1} ± {:.1} |", it.value, it.uncertainty),
        None => " – |".to_owned(),
    };
    cells.into_iter().map(cell).collect()
}
