#![allow(dead_code, reason = "each test file uses only some helpers")]

use std::path::PathBuf;

use trainer::{Environment, SessionView, Trainer, TrainerError, Turn};

pub fn environment(database: impl Into<PathBuf>) -> Environment {
    Environment {
        clock: Box::new(|| jiff::civil::date(2026, 1, 1)),
        seed: 1,
        database: database.into(),
    }
}

/// A Trainer with the content that ships in the app and no saved progress.
pub fn trainer() -> Trainer {
    Trainer::open(environment(":memory:")).unwrap()
}

/// A Trainer with the given content files instead of the shipped ones.
pub fn trainer_with(files: &[&str]) -> Result<Trainer, TrainerError> {
    Trainer::with_content(environment(":memory:"), files)
}

/// An Opening file for `side` with one Line per entry in `lines`.
/// Moves are separated by spaces and all get an explanation.
/// The Opening's id is the first Line's moves.
pub fn opening(side: &str, lines: &[(&str, &str)]) -> String {
    let group = if side == "white" {
        "white"
    } else {
        "black-vs-e4"
    };
    let mut file = format!(
        "id = \"{}\"
name = \"Test\"
eco = \"A00\"\nside = \"{side}\"\ngroup = \"{group}\"\n",
        lines[0].1
    );
    for (id, moves) in lines {
        let moves: Vec<_> = moves
            .split(' ')
            .map(|san| format!("[\"{san}\", \"Why.\"]"))
            .collect();
        file += &format!(
            "[[lines]]\nid = \"{id}\"\nname = \"Test\"\nmoves = [{}]\n",
            moves.join(", ")
        );
    }
    file
}

/// Plays the move the arrow points out, whoever is to move.
pub fn follow_arrow(trainer: &mut Trainer, view: &SessionView) -> SessionView {
    let next = view.next_move.as_ref().unwrap();
    match view.turn {
        Turn::Player => trainer.play_move(&next.from, &next.to).unwrap().session,
        Turn::Opponent => trainer.play_opponent_move().unwrap(),
        Turn::Complete => panic!("a complete line has no next move"),
    }
}

/// Learns a Line from start to end and returns the last view.
pub fn learn(trainer: &mut Trainer, line: &str) -> SessionView {
    let mut view = trainer.start_learning(line).unwrap();
    while view.turn != Turn::Complete {
        view = follow_arrow(trainer, &view);
    }
    view
}
