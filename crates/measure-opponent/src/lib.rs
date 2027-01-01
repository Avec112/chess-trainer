//! Compares the moves the opponent plays with those of players on Lichess, in
//! the same positions.

mod report;
mod sample;

use std::{fmt, str::FromStr};

use trainer::{JudgedLine, Level, Score};

pub use report::{
    Average, Measured, Moves, best, measure, opponent, played, random, read_moves as read_chances,
};
pub use sample::{PER_LEVEL, TO_TUNE, sample};

/// A position from a game, where a player is to move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Sampled {
    pub level: Level,
    /// Whether it is for tuning the opponent. The others are to check it.
    pub to_tune: bool,
    pub fen: String,
    /// The move the player made, written as `e2e4`.
    pub played: String,
}

/// The same position with what the Engine says about it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Judged {
    pub sampled: Sampled,
    /// Every legal move, the best first, for the player to move.
    pub moves: Vec<(String, Score)>,
    /// What the app gets when it asks for the opponent's moves. Only the first
    /// move of each line.
    pub shallow: Vec<JudgedLine>,
}

impl fmt::Display for Judged {
    /// One row, with tabs between the fields.
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let Sampled {
            level,
            to_tune,
            fen,
            played,
        } = &self.sampled;
        let part = if *to_tune { "tune" } else { "check" };
        write!(f, "{}\t{part}\t{fen}\t{played}\t", level.name())?;
        write_moves(f, self.moves.iter().map(|(uci, score)| (uci, *score)))?;
        write!(f, "\t")?;
        write_moves(
            f,
            self.shallow.iter().map(|line| (&line.moves[0], line.score)),
        )
    }
}

fn write_moves<'a>(
    f: &mut fmt::Formatter,
    moves: impl Iterator<Item = (&'a String, Score)>,
) -> fmt::Result {
    for (index, (uci, score)) in moves.enumerate() {
        let space = if index == 0 { "" } else { " " };
        match score {
            Score::Pawns(hundredths) => write!(f, "{space}{uci}:{hundredths}")?,
            Score::Mate(moves) => write!(f, "{space}{uci}:#{moves}")?,
        }
    }
    Ok(())
}

impl FromStr for Judged {
    type Err = String;

    fn from_str(row: &str) -> Result<Self, String> {
        let read = || {
            let mut fields = row.split('\t');
            let level = fields.next()?;
            let sampled = Sampled {
                level: Level::ALL.into_iter().find(|it| it.name() == level)?,
                to_tune: match fields.next()? {
                    "tune" => true,
                    "check" => false,
                    _ => return None,
                },
                fen: fields.next()?.to_owned(),
                played: fields.next()?.to_owned(),
            };
            let moves = read_moves(fields.next()?)?;
            let shallow = read_moves(fields.next()?)?.into_iter();
            let shallow = shallow.map(|(uci, score)| JudgedLine {
                score,
                moves: vec![uci],
            });
            let judged = Self {
                shallow: shallow.collect(),
                moves,
                sampled,
            };
            // Without it nothing can be said about the player.
            let knows_played = judged
                .moves
                .iter()
                .any(|(uci, _)| *uci == judged.sampled.played);
            knows_played.then_some(judged)
        };
        read().ok_or_else(|| format!("not a judged position: {row}"))
    }
}

fn read_moves(field: &str) -> Option<Vec<(String, Score)>> {
    let read = |one: &str| {
        let (uci, score) = one.split_once(':')?;
        let score = match score.strip_prefix('#') {
            Some(moves) => Score::Mate(moves.parse().ok()?),
            None => Score::Pawns(score.parse().ok()?),
        };
        Some((uci.to_owned(), score))
    };
    field.split(' ').map(read).collect()
}
