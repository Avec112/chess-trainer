//! Where the player's games leave the Lines of an Opening, and what to show of it.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashMap, hash_map::Entry},
};

use jiff::civil::Date;
use serde::Serialize;

use crate::{Opening, content::position_text, games::Departure, plan::Plan, snapshot};

/// The fewest games in a position to show it. Once may be chance.
const FEWEST_GAMES: u32 = 2;

const MOST_POSITIONS: usize = 3;

/// What the player's games say about one Opening.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FromGames {
    /// When the Accounts of the Selection were checked, the one that waited
    /// longest. `None` if none was.
    pub looked_up_days_ago: Option<i32>,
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

/// A position in the Lines of an Opening where the player is to move. All Lines
/// there call for the same move.
struct InLines<'a> {
    line: &'a str,
    step: usize,
    line_move: &'a str,
    /// The first day the player learned a Line whose learned part has it.
    // shortcut: a Line keeps its first date also when the rest of it is learned
    // later. Store that day too if Lines often become longer.
    learned_on: Option<Date>,
}

/// `learned_on` has the day each Line was learned.
fn in_lines<'a>(
    opening: &'a Opening,
    plan: &Plan,
    learned_on: &HashMap<String, Date>,
) -> HashMap<String, InLines<'a>> {
    let mut found: HashMap<String, InLines> = HashMap::new();
    for line in &opening.lines {
        let learned_to = plan.learned_to(line).unwrap_or(0);
        let day = learned_on.get(&line.id).copied();
        for (step, board, san) in snapshot::positions(opening, line, line.end()) {
            let new = InLines {
                line: &line.id,
                step,
                line_move: san,
                learned_on: day.filter(|_| step < learned_to),
            };
            match found.entry(position_text(&board)) {
                Entry::Vacant(entry) => {
                    entry.insert(new);
                }
                Entry::Occupied(mut entry) => match (entry.get().learned_on, new.learned_on) {
                    (None, Some(_)) => {
                        entry.insert(new);
                    }
                    (Some(known), Some(day)) => {
                        entry.get_mut().learned_on = Some(known.min(day));
                    }
                    _ => {}
                },
            }
        }
    }
    found
}

/// What to show of the departures, which have the day of each game.
pub(crate) fn positions(
    opening: &Opening,
    plan: &Plan,
    learned_on: &HashMap<String, Date>,
    departures: BTreeMap<Departure, Vec<Option<Date>>>,
) -> Vec<LeftPosition> {
    let in_lines = in_lines(opening, plan, learned_on);
    let mut played: BTreeMap<String, Vec<PlayedInstead>> = BTreeMap::new();
    for (departure, mut days) in departures {
        if departure.opening_id != opening.id {
            continue;
        }
        let Some(at) = in_lines.get(&departure.position) else {
            continue;
        };
        // Only games after learning can show that a move was forgotten.
        days.retain(|&day| {
            at.learned_on
                .is_none_or(|learned_on| day > Some(learned_on))
        });
        if !days.is_empty() {
            let moves = played.entry(departure.position).or_default();
            moves.push(PlayedInstead {
                san: departure.san,
                games: days.len() as u32,
            });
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
                learned: at.learned_on.is_some(),
                position,
            }
        })
        .collect();
    // The earliest of those that are equally common.
    positions.sort_by_key(|it| (Reverse(total(&it.played)), it.step));
    positions.truncate(MOST_POSITIONS);
    positions
}
