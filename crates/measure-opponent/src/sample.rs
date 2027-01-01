//! Picks positions from games on Lichess.

use std::io::{self, BufRead};

use count_moves::{Tags, is_complete, moves};
use cozy_chess::{Board, util};
use fastrand::Rng;
use trainer::Level;

use crate::Sampled;

pub const TO_TUNE: usize = 2000;
/// 1000 of them are left to check what was tuned.
pub const PER_LEVEL: usize = 3000;

/// The move numbers after most openings and before most endings.
const FIRST_MOVE: usize = 10;
const LAST_MOVE: usize = 40;
/// With fewer seconds left, mistakes come from the clock.
const LEAST_TIME: u32 = 60;

/// A game with the move to look at, counted from 0 for both sides.
struct Picked {
    game: String,
    index: usize,
}

/// One position from each of `per_level` games at each Level, picked at random
/// from all the games that suit. The first `to_tune` are for tuning.
pub fn sample(
    mut pgn: impl BufRead,
    per_level: usize,
    to_tune: usize,
    random: &mut Rng,
) -> io::Result<Vec<Sampled>> {
    let mut picked: [Vec<Picked>; Level::ALL.len()] = Default::default();
    let mut suited = [0; Level::ALL.len()];
    let mut tags = Tags::default();
    let mut line = vec![];
    while pgn.read_until(b'\n', &mut line)? > 0 {
        let text = String::from_utf8_lossy(&line);
        let text = text.trim();
        if text.starts_with('[') {
            tags.read(text);
        } else if is_complete(text)
            && tags.is_slow
            && !tags.has_bot
            && let Some(level) = tags.level()
            && let Some(index) = random_move(text, random)
        {
            let (picked, suited) = (&mut picked[level as usize], &mut suited[level as usize]);
            *suited += 1;
            // Every game has the same chance, however many there are.
            let place = if picked.len() < per_level {
                picked.len()
            } else {
                random.usize(..*suited)
            };
            let game = || Picked {
                game: text.to_owned(),
                index,
            };
            if place == picked.len() {
                picked.push(game());
            } else if place < per_level {
                picked[place] = game();
            }
        }
        line.clear();
    }
    let mut sampled = vec![];
    for (level, mut picked) in Level::ALL.into_iter().zip(picked) {
        // The places say something about when the games were played.
        random.shuffle(&mut picked);
        let found = picked.iter().filter_map(|Picked { game, index }| {
            let (fen, played) = position(game, *index)?;
            Some((fen, played))
        });
        sampled.extend(found.enumerate().map(|(place, (fen, played))| Sampled {
            level,
            to_tune: place < to_tune,
            fen,
            played,
        }));
    }
    Ok(sampled)
}

/// One of the moves that suit. `None` if there is none.
fn random_move(game: &str, random: &mut Rng) -> Option<usize> {
    let clocks: Option<Vec<_>> = game.split("[%clk ").skip(1).map(seconds).collect();
    let clocks = clocks?;
    // Otherwise a clock cannot be told to belong to a move.
    if clocks.len() != moves(game).count() {
        return None;
    }
    let indexes = 2 * (FIRST_MOVE - 1)..clocks.len().min(2 * LAST_MOVE);
    // The time the player had is what the clock showed after their last move.
    let suited: Vec<_> = indexes
        .filter(|index| clocks[index - 2] >= LEAST_TIME)
        .collect();
    random.choice(suited)
}

/// Reads `0:09:58]` and what follows.
fn seconds(clock: &str) -> Option<u32> {
    let (clock, _) = clock.split_once(']')?;
    clock.split(':').try_fold(0, |seconds, part| {
        Some(seconds * 60 + part.parse::<u32>().ok()?)
    })
}

/// The position before a move, and the move. `None` if a move is not legal.
fn position(game: &str, index: usize) -> Option<(String, String)> {
    let mut board = Board::default();
    let mut moves = moves(game);
    for san in moves.by_ref().take(index) {
        board.play(util::parse_san_move(&board, san).ok()?);
    }
    let played = util::parse_san_move(&board, moves.next()?).ok()?;
    let played = util::display_uci_move(&board, played).to_string();
    Some((board.to_string(), played))
}
