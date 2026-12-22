//! The Trainer owns every training rule and all opening content. The UI only
//! sends player actions here and renders what comes back.

mod content;
mod position;

use std::path::PathBuf;

use serde::Serialize;

use content::Opening;
pub use content::{ContentError, RegisterGroup, Side};
pub use position::{PlacedPiece, PlayedMove, Position};

const SHIPPED_CONTENT: &[&str] = &[include_str!("../../../content/italian-game.toml")];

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
    #[expect(dead_code, reason = "first needed when progress is stored (#4)")]
    environment: Environment,
    openings: Vec<Opening>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningSummary {
    pub name: String,
    pub eco: String,
    pub side: Side,
    pub group: RegisterGroup,
    pub lines: Vec<LineSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineSummary {
    pub id: String,
    pub name: String,
}

/// A Line with every position in it, from the starting position to the end.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LineView {
    pub id: String,
    pub name: String,
    pub opening: String,
    pub side: Side,
    pub positions: Vec<Position>,
}

impl Trainer {
    /// Opens the Trainer with the content that ships in the app.
    pub fn open(environment: Environment) -> Result<Self, ContentError> {
        Self::with_content(environment, SHIPPED_CONTENT)
    }

    /// Opens the Trainer with other content. Each file holds one Opening.
    pub fn with_content(environment: Environment, files: &[&str]) -> Result<Self, ContentError> {
        Ok(Self {
            environment,
            openings: content::load(files)?,
        })
    }

    pub fn openings(&self) -> Vec<OpeningSummary> {
        self.openings.iter().map(Opening::summary).collect()
    }

    pub fn line(&self, id: &str) -> Option<LineView> {
        self.openings
            .iter()
            .find_map(|opening| opening.line_view(id))
    }
}
