//! Packs of Exercises that the player fetches, and the wait between them.

use jiff::{Timestamp, ToSpan};
use serde::Serialize;

use crate::{ContentError, Level, Motif};

/// The wait after a fetch, and after the first that fails.
const WAIT_MINUTES: u32 = 10;
const LONGEST_WAIT_MINUTES: u32 = 24 * 60;

/// More Exercises are recommended when fewer than this are unsolved.
pub(crate) const FEW_UNSOLVED: usize = 200;

/// A file with Exercises for one Motif at one Level. It is known before it is
/// fetched, and never changes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pack {
    pub(crate) motif: Motif,
    pub(crate) level: Level,
    number: u32,
    /// The release on GitHub that has the file.
    pub release: String,
    pub exercises: usize,
    /// The size of the compressed file.
    pub bytes: usize,
    /// The checksum of the compressed file, as lower case hexadecimals.
    pub sha256: String,
}

impl Pack {
    /// Reads `packs.csv`, with `motif,level,number,exercises,bytes,sha256` in each row,
    /// and then the release, unless it is the first.
    pub(crate) fn read_all(file: &str) -> Result<Vec<Self>, ContentError> {
        let read = |row: &str| {
            let mut fields = row.split(',');
            let motif = fields.next()?;
            // Exercises from the player's own games come in no Pack.
            let mut motifs = Motif::ALL.into_iter().filter(|&it| it != Motif::YourGames);
            let pack = Self {
                motif: motifs.find(|it| it.name() == motif)?,
                level: Level::from_name(fields.next()?)?,
                number: fields.next()?.parse().ok()?,
                exercises: fields.next()?.parse().ok()?,
                bytes: fields.next()?.parse().ok()?,
                sha256: fields.next()?.to_owned(),
                release: fields.next().unwrap_or("exercises-1").to_owned(),
            };
            // It becomes a part of an address.
            let release = pack.release.strip_prefix("exercises-")?;
            let is_number = !release.is_empty() && release.bytes().all(|it| it.is_ascii_digit());
            (is_number && fields.next().is_none()).then_some(pack)
        };
        file.lines()
            .map(|row| {
                read(row).ok_or_else(|| ContentError::InvalidPack {
                    row: row.to_owned(),
                })
            })
            .collect()
    }

    /// The name of the file, without extensions.
    pub fn name(&self) -> String {
        let (motif, level) = (self.motif.name(), self.level.name());
        format!("{motif}-{level}-{}", self.number)
    }
}

/// The Pack the player can fetch next.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NextPack {
    pub exercises: usize,
    pub bytes: usize,
    /// Whether few Exercises are left to solve.
    pub is_recommended: bool,
}

/// What the player fetches. Each has a wait of its own.
#[derive(Debug, Clone, Copy)]
pub(crate) enum Fetched {
    Pack,
    Engine,
    /// Maia-3, which plays like people.
    Maia,
}

impl Fetched {
    /// What the names of its settings start with.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Pack => "pack",
            Self::Engine => "engine",
            Self::Maia => "maia",
        }
    }
}

/// The last time the player fetched a Pack, the Engine or Maia.
#[derive(Debug, Clone, Copy)]
pub(crate) struct LastFetch {
    pub(crate) asked_at: Timestamp,
    /// How many have failed since one last worked.
    pub(crate) failures: u32,
}

impl LastFetch {
    /// The minutes until the player may fetch again. `None` when they may.
    pub(crate) fn minutes_left(&self, now: Timestamp) -> Option<u32> {
        let doubled = 2_u32.saturating_pow(self.failures.saturating_sub(1));
        let wait = WAIT_MINUTES
            .saturating_mul(doubled)
            .min(LONGEST_WAIT_MINUTES);
        // If the clock was ahead when the player asked, they must not wait for years.
        if now < self.asked_at {
            return None;
        }
        let opens_at = self.asked_at + i64::from(wait).minutes();
        let seconds = u32::try_from(opens_at.as_second() - now.as_second()).ok()?;
        (seconds > 0).then(|| seconds.div_ceil(60))
    }
}
