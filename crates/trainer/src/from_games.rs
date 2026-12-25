//! Where the player's games leave the Lines of an Opening, and what to show of it.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap, hash_map::Entry},
};

use cozy_chess::{Board, Move, util};
use jiff::civil::Date;
use serde::Serialize;

use crate::{Opening, Period, content::position_text, plan::Plan, snapshot};

/// The fewest games in a position to show it. Once may be chance.
const FEWEST_GAMES: u32 = 2;

const MOST_POSITIONS: usize = 3;

/// What the player's games say about one Opening.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FromGames {
    /// `None` if no games are counted.
    pub looked_up_days_ago: Option<i32>,
    /// The period of the games, as in `YourOpenings`.
    pub used_period: Period,
    /// The most frequent first.
    pub positions: Vec<LeftPosition>,
}

/// A position where the player has left the Lines.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LeftPosition {
    /// Identifies the position.
    pub position: String,
    /// As players number moves.
    pub move_number: usize,
    /// The most frequent first.
    pub played: Vec<PlayedInstead>,
    pub line_move: String,
    /// The id of a Line through the position, a Learned one if there is any.
    pub line: String,
    /// How many moves of the Line come before the position.
    pub step: usize,
    pub learned: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PlayedInstead {
    pub san: String,
    pub games: u32,
}

/// One move from one position, as stored.
pub(crate) struct StoredDeparture {
    pub(crate) position: String,
    pub(crate) san: String,
    pub(crate) games: u32,
    pub(crate) after_learning: u32,
}

/// The first day the player learned a Line whose learned part has each position,
/// by Opening and position.
// shortcut: a Line keeps its first date also when the rest of it is learned
// later. Store that day too if Lines often become longer.
pub(crate) fn learned_on(
    openings: &[Opening],
    plan: &Plan,
    lines: &HashMap<String, Date>,
) -> HashMap<(String, String), Date> {
    let mut first = HashMap::new();
    for opening in openings {
        for line in &opening.lines {
            let (Some(end), Some(&day)) = (plan.learned_to(line), lines.get(&line.id)) else {
                continue;
            };
            for (_, board, _) in snapshot::positions(opening, line, end) {
                let key = (opening.id.clone(), position_text(&board));
                let known = first.entry(key).or_insert(day);
                *known = day.min(*known);
            }
        }
    }
    first
}

/// A position in the Lines of an Opening where the player is to move. All Lines
/// there call for the same move.
struct InLines<'a> {
    board: Board,
    line: &'a str,
    step: usize,
    line_move: &'a str,
    learned: bool,
}

fn parse(board: &Board, san: &str) -> Option<Move> {
    util::parse_san_move(board, san).ok()
}

fn in_lines<'a>(opening: &'a Opening, plan: &Plan) -> HashMap<String, InLines<'a>> {
    let mut found: HashMap<String, InLines> = HashMap::new();
    for line in &opening.lines {
        let learned_to = plan.learned_to(line).unwrap_or(0);
        for (step, board, san) in snapshot::positions(opening, line, line.end()) {
            let learned = step < learned_to;
            let new = InLines {
                board,
                line: &line.id,
                step,
                line_move: san,
                learned,
            };
            match found.entry(position_text(&new.board)) {
                Entry::Vacant(entry) => {
                    entry.insert(new);
                }
                Entry::Occupied(mut entry) if learned && !entry.get().learned => {
                    entry.insert(new);
                }
                Entry::Occupied(_) => {}
            }
        }
    }
    found
}

/// What to show of the stored departures. A position that is no longer in the
/// Lines is left out, and so is a move that now is in them.
pub(crate) fn positions(
    opening: &Opening,
    plan: &Plan,
    departures: Vec<StoredDeparture>,
) -> Vec<LeftPosition> {
    let in_lines = in_lines(opening, plan);
    let mut played: BTreeMap<String, Vec<PlayedInstead>> = BTreeMap::new();
    for departure in departures {
        let Some(at) = in_lines.get(&departure.position) else {
            continue;
        };
        // Only games after learning can show that a move was forgotten.
        let games = if at.learned {
            departure.after_learning
        } else {
            departure.games
        };
        let played_move = parse(&at.board, &departure.san);
        if games > 0 && played_move.is_some_and(|it| Some(it) != parse(&at.board, at.line_move)) {
            let san = departure.san;
            let moves = played.entry(departure.position).or_default();
            moves.push(PlayedInstead { san, games });
        }
    }
    let total = |moves: &[PlayedInstead]| moves.iter().map(|it| it.games).sum::<u32>();
    let mut positions: Vec<_> = played
        .into_iter()
        .filter(|(_, moves)| total(moves) >= FEWEST_GAMES)
        .map(|(position, mut moves)| {
            moves.sort_by_key(|it| Reverse(it.games));
            let at = &in_lines[&position];
            LeftPosition {
                move_number: at.step / 2 + 1,
                played: moves,
                line_move: at.line_move.to_owned(),
                line: at.line.to_owned(),
                step: at.step,
                learned: at.learned,
                position,
            }
        })
        .collect();
    // The earliest of those that are equally common.
    positions.sort_by_key(|it| (Reverse(total(&it.played)), it.step));
    positions.truncate(MOST_POSITIONS);
    positions
}
