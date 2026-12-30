//! Whether a difference is more than chance.

use std::f64::consts::LN_10;

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Change {
    Better,
    LooksBetter,
    NoClearChange,
    LooksLower,
    Lower,
}

impl Change {
    pub(crate) fn from_z(z: f64) -> Self {
        match z {
            z if z > 1.645 => Self::Better,
            z if z >= 1.0 => Self::LooksBetter,
            z if z > -1.0 => Self::NoClearChange,
            z if z >= -1.645 => Self::LooksLower,
            _ => Self::Lower,
        }
    }
}

/// `z` for the newest games of each group, as the opponents' ratings and the
/// score (0, 0.5 or 1).
pub(crate) fn strength_z(before: &[(u32, f64)], since: &[(u32, f64)]) -> f64 {
    let (before, before_error) = strength(before);
    let (since, since_error) = strength(since);
    (since - before) / before_error.hypot(since_error)
}

/// The rating that best explains the results, and its uncertainty.
fn strength(games: &[(u32, f64)]) -> (f64, f64) {
    // One win and one loss against the average opponent keep it finite when all
    // games are won or lost.
    let average = games.iter().map(|&(it, _)| f64::from(it)).sum::<f64>() / games.len() as f64;
    let opponents = || {
        let games = games.iter().map(|&(it, _)| f64::from(it));
        games.chain([average, average])
    };
    let expected =
        |rating: f64, opponent: f64| 1.0 / (1.0 + 10f64.powf((opponent - rating) / 400.0));
    let score = games.iter().map(|&(_, score)| score).sum::<f64>() + 1.0;

    // The expected score only rises with the rating, so halving finds it.
    let (mut low, mut high) = (-10_000.0, 20_000.0);
    for _ in 0..50 {
        let middle = (low + high) / 2.0;
        if opponents().map(|it| expected(middle, it)).sum::<f64>() < score {
            low = middle;
        } else {
            high = middle;
        }
    }
    let variance: f64 = opponents()
        .map(|it| expected(low, it) * (1.0 - expected(low, it)))
        .sum();
    (low, 400.0 / (LN_10 * variance.sqrt()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_limit_belongs_to_the_looks_words() {
        assert_eq!(Change::from_z(1.0), Change::LooksBetter);
        assert_eq!(Change::from_z(1.645), Change::LooksBetter);
        assert_eq!(Change::from_z(-1.0), Change::LooksLower);
        assert_eq!(Change::from_z(-1.645), Change::LooksLower);
    }
}
