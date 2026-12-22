//! Reads Opening files.

use std::collections::{HashMap, HashSet};

use cozy_chess::{Board, Color, util};
use serde::{Deserialize, Serialize};

use crate::{LineSummary, LineView, OpeningSummary, PlayedMove, Position};

#[derive(Debug, thiserror::Error)]
pub enum ContentError {
    #[error("malformed opening file: {0}")]
    Malformed(#[from] toml::de::Error),
    #[error("line {line}: {san} is not a legal move")]
    IllegalMove { line: String, san: String },
    #[error("line {line}: {san} has no explanation")]
    MissingExplanation { line: String, san: String },
    #[error("line {line}: must end on a move by the player")]
    EndsOnOpponentMove { line: String },
    #[error("line {line}: plays {san} where another line in the opening plays {other}")]
    ConflictingMove {
        line: String,
        san: String,
        other: String,
    },
    #[error("line {line}: this id is used more than once")]
    DuplicateLine { line: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Side {
    White,
    Black,
}

impl Side {
    fn is_to_move(self, board: &Board) -> bool {
        match board.side_to_move() {
            Color::White => self == Side::White,
            Color::Black => self == Side::Black,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RegisterGroup {
    White,
    BlackVsE4,
    BlackVsD4,
}

/// An Opening exactly as written in its file.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct OpeningFile {
    name: String,
    eco: String,
    side: Side,
    group: RegisterGroup,
    lines: Vec<LineFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LineFile {
    id: String,
    name: String,
    /// Pairs of notation and explanation.
    moves: Vec<(String, String)>,
}

/// An Opening that has passed every content rule.
pub(crate) struct Opening {
    name: String,
    eco: String,
    side: Side,
    group: RegisterGroup,
    lines: Vec<Line>,
}

struct Line {
    id: String,
    name: String,
    positions: Vec<Position>,
}

/// The player's one correct move in each position of an Opening, by position hash.
type CorrectMoves = HashMap<u64, String>;

impl Line {
    fn check(
        file: LineFile,
        side: Side,
        correct_moves: &mut CorrectMoves,
    ) -> Result<Self, ContentError> {
        let line = || file.id.clone();
        let mut board = Board::default();
        let mut positions = vec![Position::new(&board, None)];
        for (san, explanation) in &file.moves {
            let san = || san.clone();
            let played =
                util::parse_san_move(&board, &san()).map_err(|_| ContentError::IllegalMove {
                    line: line(),
                    san: san(),
                })?;
            if explanation.trim().is_empty() {
                return Err(ContentError::MissingExplanation {
                    line: line(),
                    san: san(),
                });
            }
            let last_move = PlayedMove::new(&board, played, explanation);
            if side.is_to_move(&board) {
                let correct = correct_moves
                    .entry(board.hash_without_ep())
                    .or_insert_with(|| last_move.san.clone());
                if *correct != last_move.san {
                    let other = correct.clone();
                    return Err(ContentError::ConflictingMove {
                        line: line(),
                        san: san(),
                        other,
                    });
                }
            }
            board.play(played);
            positions.push(Position::new(&board, Some(last_move)));
        }
        if file.moves.is_empty() || side.is_to_move(&board) {
            return Err(ContentError::EndsOnOpponentMove { line: line() });
        }
        Ok(Self {
            id: file.id,
            name: file.name,
            positions,
        })
    }
}

impl Opening {
    fn check(file: OpeningFile) -> Result<Self, ContentError> {
        let mut correct_moves = CorrectMoves::new();
        let lines = file
            .lines
            .into_iter()
            .map(|line| Line::check(line, file.side, &mut correct_moves))
            .collect::<Result<_, _>>()?;
        Ok(Self {
            name: file.name,
            eco: file.eco,
            side: file.side,
            group: file.group,
            lines,
        })
    }

    pub(crate) fn line_view(&self, id: &str) -> Option<LineView> {
        let line = self.lines.iter().find(|line| line.id == id)?;
        Some(LineView {
            id: line.id.clone(),
            name: line.name.clone(),
            opening: self.name.clone(),
            side: self.side,
            positions: line.positions.clone(),
        })
    }

    pub(crate) fn summary(&self) -> OpeningSummary {
        OpeningSummary {
            name: self.name.clone(),
            eco: self.eco.clone(),
            side: self.side,
            group: self.group,
            lines: self
                .lines
                .iter()
                .map(|line| LineSummary {
                    id: line.id.clone(),
                    name: line.name.clone(),
                })
                .collect(),
        }
    }
}

pub(crate) fn load(files: &[&str]) -> Result<Vec<Opening>, ContentError> {
    let openings = files
        .iter()
        .map(|file| Opening::check(toml::from_str(file)?))
        .collect::<Result<Vec<_>, _>>()?;
    let mut ids = HashSet::new();
    for line in openings.iter().flat_map(|opening| &opening.lines) {
        if !ids.insert(&line.id) {
            return Err(ContentError::DuplicateLine {
                line: line.id.clone(),
            });
        }
    }
    Ok(openings)
}
