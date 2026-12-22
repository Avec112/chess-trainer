#![allow(dead_code, reason = "each test file uses only some helpers")]

use trainer::{ContentError, Environment, Trainer};

pub fn environment() -> Environment {
    Environment {
        clock: Box::new(|| jiff::civil::date(2026, 1, 1)),
        seed: 1,
        database: std::env::temp_dir().join("chess-trainer-test.sqlite"),
    }
}

/// A Trainer with the content that ships in the app.
pub fn trainer() -> Trainer {
    Trainer::open(environment()).unwrap()
}

/// A Trainer with the given content files instead of the shipped ones.
pub fn trainer_with(files: &[&str]) -> Result<Trainer, ContentError> {
    Trainer::with_content(environment(), files)
}
