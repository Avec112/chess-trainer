//! Chooses the move of an opponent among the Engine's best, for when the player
//! plays on, or among those that people play. From the Engine's, it plays moves
//! that are somewhat worse than the best, but never gives a piece away. From
//! people's, it errs as often as players at the player's Level.

use std::collections::HashSet;

use fastrand::Rng;
use serde::{Deserialize, Serialize};

use crate::{ExploredMove, JudgedLine, Level, Score, Unjudged};

/// How many moves the player sees that the opponent considers.
const MOST_CONSIDERED: usize = 3;

/// What the app does with the opponent's moves when the player plays on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum OpponentHelp {
    /// Nothing: the player moves for both sides.
    Player,
    /// Shows what the opponent would play.
    Show,
    /// Shows it, and then plays it.
    Play,
}

impl OpponentHelp {
    const ALL: [Self; 3] = [Self::Player, Self::Show, Self::Play];

    /// The name it is stored under, the same as in the UI.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Player => "player",
            Self::Show => "show",
            Self::Play => "play",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|help| help.name() == name)
    }
}

/// How well the opponent plays.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Strength {
    /// As suits the player's Level.
    Level,
    Best,
}

impl Strength {
    /// The name it is stored under, the same as in the UI.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Level => "level",
            Self::Best => "best",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        [Self::Level, Self::Best]
            .into_iter()
            .find(|strength| strength.name() == name)
    }
}

/// The help the player wants when they play on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Help {
    pub opponent: OpponentHelp,
    pub strength: Strength,
    /// Whether the best move is pointed out when the player is to move.
    pub shows_own: bool,
}

/// It is chosen for each of two places, since a Turning Point is there to be
/// looked into, and the others to be played on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlayOnHelp {
    /// Where a Line, a Snapshot or an Exercise is complete, and in an Opening.
    pub complete: Help,
    /// Also for the Exercises made from them.
    pub turning_points: Help,
}

/// The moves the opponent considers, as the UI shows them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Considered {
    /// At most three, the best or the most likely first. Never empty.
    pub moves: Vec<ExploredMove>,
    /// Which of them it plays, counted from 0.
    pub plays: usize,
}

/// How much worse than the best the opponent's moves may be.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weakness {
    /// The most a move may be worse, in hundredths of a pawn. Less than a piece.
    pub margin: i32,
    /// How fast a move gets rarer as it gets worse. At 0, all within the margin
    /// are equally likely.
    pub steepness: f64,
}

impl Weakness {
    /// A first guess, to be tuned when it is measured.
    pub fn of(level: Level) -> Self {
        let margin = match level {
            Level::Beginner => 150,
            Level::Improving => 100,
            Level::Experienced => 50,
        };
        Self {
            margin,
            steepness: 4.0,
        }
    }

    /// How likely a move is against the best one, by how much worse it is. Without
    /// this, a move that only wastes time is played as often as a good one.
    fn chance(self, worse: i32) -> f64 {
        (-self.steepness * f64::from(worse) / f64::from(self.margin)).exp()
    }
}

/// A mate counts more than any number of pawns. A quicker one counts so much more
/// that no slower one is played: otherwise the opponent could put it off forever.
fn worth(score: Score) -> i32 {
    match score {
        Score::Pawns(hundredths) => hundredths.clamp(-50_000, 50_000),
        Score::Mate(moves @ 1..) => 200_000 - 1000 * moves.min(100),
        Score::Mate(_) => -100_000,
    }
}

/// `lines` are the Engine's best in the position, the best first. `None` if none
/// of them starts with a legal move.
pub fn consider(
    unjudged: &Unjudged,
    lines: &[JudgedLine],
    weakness: Weakness,
    random: &mut Rng,
) -> Option<Considered> {
    let board = &unjudged.board;
    // The Engine is another program, so what it says is checked.
    let legal = lines.iter().filter_map(|line| {
        let considered = ExploredMove::read(board, line.moves.first()?)?;
        Some((worth(line.score), considered))
    });
    let legal: Vec<_> = legal.collect();
    let best = legal.iter().map(|(worth, _)| *worth).max()?;
    // A pawn that can become a queen or a rook is one move on the board.
    let mut seen = HashSet::new();
    let possible = legal
        .into_iter()
        .filter(|(worth, _)| best - worth <= weakness.margin)
        .filter(|(_, it)| seen.insert((it.shown.from.clone(), it.shown.to.clone())));
    let (chances, mut moves): (Vec<_>, Vec<_>) = possible
        .map(|(worth, considered)| (weakness.chance(best - worth), considered))
        .unzip();
    let mut left = chances.clone();
    let mut places: Vec<_> = (0..moves.len().min(MOST_CONSIDERED))
        .map(|_| {
            let place = pick(&left, random);
            left[place] = 0.0;
            place
        })
        .collect();
    places.sort_unstable();
    let considered: Vec<_> = places.iter().map(|&place| chances[place]).collect();
    let mut place = 0..;
    moves.retain(|_| places.contains(&place.next().expect("there is no last number")));
    Some(Considered {
        plays: pick(&considered, random),
        moves,
    })
}

/// What fits the size of the mistakes at each Level best, as measured in
/// `docs/research/2027-01-01-measured-opponent.md`. Not the ratings in the Level.
/// The texts in the UI and the README tell these numbers too.
pub(crate) fn maia_rating(level: Level) -> u32 {
    match level {
        Level::Beginner => 1050,
        Level::Improving => 1300,
        Level::Experienced => 2050,
    }
}

/// How likely people are to play a move for it to be shown, unless it is played.
const LEAST_CONSIDERED: f64 = 0.05;

/// `chances` tells how likely people are to play each move, written as `e2e4`.
/// One is played by those chances, so that the opponent errs as they do. It is
/// shown with the most likely of the others. `None` if no move is legal.
pub(crate) fn consider_like_people(
    unjudged: &Unjudged,
    chances: &[(String, f64)],
    random: &mut Rng,
) -> Option<Considered> {
    let legal = chances
        .iter()
        .filter_map(|(uci, chance)| Some((*chance, ExploredMove::read(&unjudged.board, uci)?)));
    let mut legal: Vec<_> = legal.collect();
    legal.sort_by(|(one, _), (other, _)| other.total_cmp(one));
    // A pawn that can become a queen or a rook is one move on the board.
    let mut seen = HashSet::new();
    legal.retain(|(_, it)| seen.insert((it.shown.from.clone(), it.shown.to.clone())));
    if legal.is_empty() {
        return None;
    }
    let chances: Vec<_> = legal.iter().map(|(chance, _)| *chance).collect();
    let played = pick(&chances, random);
    let others = (0..legal.len()).filter(|&place| place != played);
    let others = others.filter(|&place| chances[place] >= LEAST_CONSIDERED);
    let mut shown: Vec<_> = others.take(MOST_CONSIDERED - 1).chain([played]).collect();
    shown.sort_unstable();
    Some(Considered {
        plays: shown.iter().position(|&place| place == played)?,
        moves: shown.iter().map(|&place| legal[place].1.clone()).collect(),
    })
}

/// A place, by the chances of them all. Never one without a chance.
fn pick(chances: &[f64], random: &mut Rng) -> usize {
    let mut left = random.f64() * chances.iter().sum::<f64>();
    let place = chances.iter().position(|chance| {
        left -= chance;
        left < 0.0
    });
    // Rounding can leave a little.
    place
        .or_else(|| chances.iter().rposition(|&chance| chance > 0.0))
        .unwrap_or(0)
}
