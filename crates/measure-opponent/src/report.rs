//! What a way of playing costs, and how like a player it is.

use fastrand::Rng;
use trainer::{Score, Weakness, consider, play_on};

use crate::Judged;

/// Less than a piece, since it often costs a little to take one.
const A_PIECE: i32 = 250;
/// How many times the opponent chooses in each position.
const CHOICES: usize = 200;
/// How far from 1 the chances in a position may add up to. Maia-3's are written
/// with six decimals, so at most 218 legal moves are off by 0.00011 together.
const ROUNDING: f64 = 0.0002;

/// The moves somebody plays in a position, by their place in `Judged::moves`,
/// with the chance of each.
pub type Moves = Vec<(usize, f64)>;

/// An average, and how far off it may be: in 95 of 100 samples the real one is
/// that near.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Average {
    pub value: f64,
    pub uncertainty: f64,
}

/// All but `loss` are how many of 100 moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measured {
    /// Points of the chance of winning lost in a move.
    pub loss: Average,
    /// Moves that lose at least 5, 10 and 20 points.
    pub loses: [Average; 3],
    /// A piece is given away, or not won or saved.
    pub loses_piece: Average,
    /// Of the moves where there is mate in one. `None` if there never is.
    pub misses_mate: Option<Average>,
    /// The opponent can mate at once, and another move prevents it.
    pub allows_mate: Average,
    /// The player's own move is played.
    pub same: Average,
}

/// The move the player made.
pub fn played(judged: &Judged) -> Moves {
    let mut moves = judged.moves.iter();
    let place = moves.position(|(uci, _)| *uci == judged.sampled.played);
    vec![(place.expect("the move was checked when it was read"), 1.0)]
}

pub fn best(_: &Judged) -> Moves {
    vec![(0, 1.0)]
}

pub fn random(judged: &Judged) -> Moves {
    let count = judged.moves.len();
    (0..count)
        .map(|place| (place, 1.0 / count as f64))
        .collect()
}

/// What the opponent in the app plays.
pub fn opponent(judged: &Judged, weakness: Weakness, random: &mut Rng) -> Moves {
    let (_, unjudged) = play_on(&judged.sampled.fen, &[]).expect("the position is legal");
    let unjudged = unjudged.expect("the game is not over");
    let mut times = vec![0; judged.moves.len()];
    for _ in 0..CHOICES {
        let considered = consider(&unjudged, &judged.shallow, weakness, random);
        let considered = considered.expect("the Engine's moves are legal");
        let uci = &considered.moves[considered.plays].uci;
        let place = judged.moves.iter().position(|(other, _)| other == uci);
        times[place.expect("every legal move is judged")] += 1;
    }
    let chances = times
        .into_iter()
        .enumerate()
        .filter(|(_, times)| *times > 0);
    chances
        .map(|(place, times)| (place, f64::from(times) / CHOICES as f64))
        .collect()
}

/// Reads the moves another program would play, from rows with the Level, the
/// position in FEN and the chance of each legal move, such as `e2e4:0.25`. They
/// are in the same order as `judged`, and the chances in a row add up to 1.
pub fn read_moves(rows: &str, judged: &[Judged]) -> Result<Vec<Moves>, String> {
    if rows.lines().count() != judged.len() {
        return Err("it does not have a row for every position".to_owned());
    }
    let read = |(row, judged): (&str, &Judged)| {
        let (level, rest) = row.split_once('\t')?;
        let (fen, chances) = rest.split_once('\t')?;
        if level != judged.sampled.level.name() || fen != judged.sampled.fen {
            return None;
        }
        let chances = chances.split(' ').map(|one| {
            let (uci, chance) = one.split_once(':')?;
            let place = judged.moves.iter().position(|(other, _)| other == uci)?;
            Some((place, chance.parse().ok()?))
        });
        chances.collect::<Option<Moves>>()
    };
    let both = (1..).zip(rows.lines().zip(judged));
    both.map(|(number, both)| {
        let moves = read(both).ok_or_else(|| format!("not the moves in a position: {}", both.0));
        moves
            .and_then(|moves| check_chances(moves, both.1))
            .map_err(|why| format!("row {number}: {why}"))
    })
    .collect()
}

fn check_chances(moves: Moves, judged: &Judged) -> Result<Moves, String> {
    // Not a number is in no range.
    if let Some((place, chance)) = moves.iter().find(|(_, it)| !(0.0..=1.0).contains(it)) {
        let (uci, _) = &judged.moves[*place];
        return Err(format!("the chance of {uci} is {chance}, not from 0 to 1"));
    }
    let sum: f64 = moves.iter().map(|(_, chance)| chance).sum();
    if (sum - 1.0).abs() > ROUNDING {
        return Err(format!("the chances add up to {sum:.6}, not 1"));
    }
    Ok(moves)
}

/// Measures somebody who plays `moves[n]` in `positions[n]`. Neither is empty.
pub fn measure(positions: &[&Judged], moves: &[Moves]) -> Measured {
    let both = || positions.iter().zip(moves);
    // The average of what a move counts, over the positions and their moves.
    let average = |counts: &dyn Fn(&Judged, usize) -> f64| {
        average(both().map(|(judged, moves)| {
            moves
                .iter()
                .map(|&(place, chance)| chance * counts(judged, place))
                .sum()
        }))
    };
    let share = |is: &dyn Fn(&Judged, usize) -> bool| {
        average(&|judged, place| if is(judged, place) { 100.0 } else { 0.0 })
    };
    let score = |judged: &Judged, place: usize| judged.moves[place].1;
    let lost = |judged: &Judged, place| {
        // A move may be valued higher than the best, since they are not always
        // searched equally far.
        (score(judged, 0).chance() - score(judged, place).chance()).max(0.0)
    };
    // How much worse than the best, in hundredths of a pawn.
    let worse = |judged: &Judged, place| pawns(score(judged, 0)) - pawns(score(judged, place));
    let with_mate: Vec<_> = both()
        .filter(|(judged, _)| score(judged, 0) == Score::Mate(1))
        .map(|(judged, moves)| {
            let missed = moves
                .iter()
                .filter(|(place, _)| score(judged, *place) != Score::Mate(1));
            // An empty sum of f64 is -0.
            0.0 + 100.0 * missed.map(|(_, chance)| chance).sum::<f64>()
        })
        .collect();
    Measured {
        loss: average(&lost),
        loses: [5.0, 10.0, 20.0].map(|least| share(&|judged, place| lost(judged, place) >= least)),
        loses_piece: share(&|judged, place| worse(judged, place) >= A_PIECE),
        misses_mate: (!with_mate.is_empty()).then(|| self::average(with_mate.into_iter())),
        allows_mate: share(&|judged, place| {
            score(judged, place) == Score::Mate(-1) && score(judged, 0) != Score::Mate(-1)
        }),
        same: share(&|judged, place| judged.moves[place].0 == judged.sampled.played),
    }
}

/// More than ten pawns makes no difference, as in `Score::chance`.
fn pawns(score: Score) -> i32 {
    match score {
        Score::Pawns(hundredths) => hundredths.clamp(-1000, 1000),
        Score::Mate(1..) => 1000,
        Score::Mate(_) => -1000,
    }
}

fn average(values: impl Iterator<Item = f64>) -> Average {
    let values: Vec<f64> = values.collect();
    let count = values.len() as f64;
    let value = values.iter().sum::<f64>() / count;
    let squares = values.iter().map(|one| (one - value).powi(2)).sum::<f64>();
    Average {
        value,
        uncertainty: 1.96 * (squares / count / count).sqrt(),
    }
}
