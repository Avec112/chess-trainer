//! The Trainer owns every training rule and all opening content. The UI only
//! sends player actions here and renders what comes back.

mod content;
mod learn;
mod position;
mod storage;

use std::path::PathBuf;

use serde::Serialize;

pub use content::{ContentError, Line, Opening, RegisterGroup, Side, TreeNode};
use learn::LearnSession;
pub use learn::{LearnView, MoveOutcome, MoveResult, Turn};
pub use position::{PlacedPiece, PlayedMove, Position, SquareMove};
use storage::Storage;

const SHIPPED_CONTENT: &[&str] = &[include_str!("../../../content/italian-game.toml")];

#[derive(Debug, thiserror::Error)]
pub enum TrainerError {
    #[error(transparent)]
    Content(#[from] ContentError),
    #[error("progress could not be read or saved: {0}")]
    Database(#[from] rusqlite::Error),
    #[error("the folder for progress could not be created: {0}")]
    Folder(#[from] std::io::Error),
    #[error("progress was saved by a newer version of the app")]
    NewerProgress,
    #[error("there is no line called {0}")]
    UnknownLine(String),
    #[error("no line is being learned")]
    NoSession,
}

/// Everything the Trainer needs from the outside world.
pub struct Environment {
    /// Today's date in the player's time zone.
    pub clock: Box<dyn Fn() -> jiff::civil::Date + Send + Sync>,
    /// Seed for every random choice.
    pub seed: u64,
    /// Where progress is stored.
    pub database: PathBuf,
}

pub struct Trainer {
    environment: Environment,
    openings: Vec<Opening>,
    storage: Storage,
    session: Option<LearnSession>,
}

/// What the register shows before an Opening is chosen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningSummary {
    pub id: String,
    pub name: String,
    pub eco: String,
    pub group: RegisterGroup,
    pub lines: usize,
    pub learned_lines: usize,
}

impl Trainer {
    /// Opens the Trainer with the content that ships in the app.
    pub fn open(environment: Environment) -> Result<Self, TrainerError> {
        Self::with_content(environment, SHIPPED_CONTENT)
    }

    /// Opens the Trainer with other content. Each file holds one Opening.
    pub fn with_content(environment: Environment, files: &[&str]) -> Result<Self, TrainerError> {
        Ok(Self {
            openings: content::load(files)?,
            storage: Storage::open(&environment.database)?,
            environment,
            session: None,
        })
    }

    pub fn openings(&self) -> Result<Vec<OpeningSummary>, TrainerError> {
        let learned = self.learned_lines()?;
        let summary = |opening: &Opening| OpeningSummary {
            id: opening.id.clone(),
            name: opening.name.clone(),
            eco: opening.eco.clone(),
            group: opening.group,
            lines: opening.lines.len(),
            learned_lines: opening
                .lines
                .iter()
                .filter(|line| learned.contains(&line.id))
                .count(),
        };
        Ok(self.openings.iter().map(summary).collect())
    }

    pub fn opening(&self, id: &str) -> Option<&Opening> {
        self.openings.iter().find(|opening| opening.id == id)
    }

    /// The ids of all Learned Lines.
    pub fn learned_lines(&self) -> Result<Vec<String>, TrainerError> {
        self.storage.learned_lines()
    }

    /// Starts Learn from the beginning of a Line, replacing any session in progress.
    pub fn start_learning(&mut self, line_id: &str) -> Result<LearnView, TrainerError> {
        let (opening, line) = self
            .openings
            .iter()
            .flat_map(|opening| opening.lines.iter().map(move |line| (opening, line)))
            .find(|(_, line)| line.id == line_id)
            .ok_or_else(|| TrainerError::UnknownLine(line_id.to_owned()))?;
        let positions = line
            .path
            .iter()
            .map(|&node| opening.tree[node].position.clone())
            .collect();
        let session = LearnSession::new(line.id.clone(), opening.side, positions);
        Ok(self.session.insert(session).view())
    }

    /// Plays a move for the player. The Line becomes a Learned Line at its end.
    pub fn play_move(&mut self, from: &str, to: &str) -> Result<MoveResult, TrainerError> {
        let session = self.session.as_mut().ok_or(TrainerError::NoSession)?;
        let outcome = session.play(from, to);
        let mut view = session.view();
        if outcome == MoveOutcome::Correct && view.turn == Turn::Complete {
            let today = (self.environment.clock)();
            let line_id = session.line_id.clone();
            self.storage.add_learned_line(&line_id, today)?;
            view.next_line = self.next_line(&line_id)?;
        }
        Ok(MoveResult {
            outcome,
            session: view,
        })
    }

    /// Plays the opponent's next move. Does nothing on the player's turn.
    pub fn play_opponent_move(&mut self) -> Result<LearnView, TrainerError> {
        let session = self.session.as_mut().ok_or(TrainerError::NoSession)?;
        session.play_opponent_move();
        Ok(session.view())
    }

    /// The first Line after this one in its Opening that is not learned,
    /// starting over from the top when needed.
    fn next_line(&self, line_id: &str) -> Result<Option<String>, TrainerError> {
        let learned = self.learned_lines()?;
        let position = |lines: &[Line]| lines.iter().position(|line| line.id == line_id);
        let Some((lines, current)) = self
            .openings
            .iter()
            .find_map(|opening| Some((&opening.lines, position(&opening.lines)?)))
        else {
            return Ok(None);
        };
        let (before, after) = lines.split_at(current);
        let next = after
            .iter()
            .chain(before)
            .find(|line| !learned.contains(&line.id));
        Ok(next.map(|line| line.id.clone()))
    }
}
