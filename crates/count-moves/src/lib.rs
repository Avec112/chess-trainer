//! Counts how often opponents play each move in the positions of the Openings,
//! in games from Lichess.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    io::{self, BufRead},
};

use trainer::{Level, Opening, moves_key};

/// The most gaps to list for one Opening.
const MOST_GAPS: usize = 15;

/// How often each move was played, at each Level, in the positions where the
/// opponent is to move or the player chooses between our Lines.
pub struct Counts {
    /// Every position in the Openings. The first is the starting position.
    positions: Vec<Position>,
    games: [u32; Level::ALL.len()],
}

#[derive(Default)]
struct Position {
    /// The moves in our Lines and the positions they lead to.
    next: BTreeMap<String, usize>,
    /// The moves played at each Level. `None` when the player has only one move here.
    played: Option<[HashMap<String, u32>; Level::ALL.len()]>,
}

/// A common reply that is missing from an Opening.
pub struct Gap {
    /// The moves from the starting position, ending with the reply.
    pub moves: String,
    /// How many of 100 games come here when the player follows our Lines.
    pub percent: f64,
}

/// Counts the games in a Lichess dump. Bullet, players outside every Level and
/// a last game that is cut off are left out.
pub fn count(mut pgn: impl BufRead, openings: &[Opening]) -> io::Result<Counts> {
    let mut counts = Counts::new(openings);
    let mut tags = Tags::default();
    let mut line = vec![];
    while pgn.read_until(b'\n', &mut line)? > 0 {
        // Names may hold anything, but moves and the tags we read are ASCII.
        let text = String::from_utf8_lossy(&line);
        let text = text.trim();
        if text.starts_with('[') {
            tags.read(text);
        } else if is_complete(text)
            && let Some(level) = tags.level()
        {
            counts.add(level, text);
        }
        line.clear();
    }
    Ok(counts)
}

/// What the tags of a game tell about it.
#[derive(Default)]
pub struct Tags {
    is_bullet: bool,
    /// Whether it is Rapid or Classical.
    pub is_slow: bool,
    /// Whether a program plays it.
    pub has_bot: bool,
    white: Option<u32>,
    black: Option<u32>,
}

impl Tags {
    /// Reads a line such as `[WhiteElo "1500"]`.
    pub fn read(&mut self, line: &str) {
        let Some((name, value)) = line.split_once(' ') else {
            return;
        };
        let value = value.trim_end_matches(']').trim_matches('"');
        match name {
            // The first tag of every game.
            "[Event" => {
                *self = Self {
                    is_bullet: value.contains("Bullet"),
                    is_slow: value.contains("Rapid") || value.contains("Classical"),
                    ..Self::default()
                }
            }
            "[WhiteElo" => self.white = value.parse().ok(),
            "[BlackElo" => self.black = value.parse().ok(),
            "[WhiteTitle" | "[BlackTitle" => self.has_bot |= value == "BOT",
            _ => {}
        }
    }

    /// The Level of the game. `None` if it does not count.
    pub fn level(&self) -> Option<Level> {
        let white = level_of(self.white?)?;
        let black = level_of(self.black?)?;
        (!self.is_bullet && white == black).then_some(white)
    }
}

fn level_of(rating: u32) -> Option<Level> {
    match rating {
        600..1100 => Some(Level::Beginner),
        1100..1500 => Some(Level::Improving),
        1500..2000 => Some(Level::Experienced),
        _ => None,
    }
}

/// Whether the moves of a game are there to the end. Lichess writes them on one
/// line, with the result last.
pub fn is_complete(moves: &str) -> bool {
    let result = moves.rsplit(' ').next();
    result.is_some_and(|result| matches!(result, "1-0" | "0-1" | "1/2-1/2" | "*"))
}

/// The moves of a game without comments, move numbers, signs and the result.
pub fn moves(text: &str) -> impl Iterator<Item = &str> {
    let mut in_comment = false;
    text.split_whitespace().filter_map(move |word| {
        if in_comment || word.starts_with('{') {
            in_comment = !word.ends_with('}');
            return None;
        }
        let san = word.trim_end_matches(['+', '#', '!', '?']);
        san.starts_with(|first: char| first.is_ascii_alphabetic())
            .then_some(san)
    })
}

impl Counts {
    fn new(openings: &[Opening]) -> Self {
        let mut counts = Self {
            positions: vec![Position::default()],
            games: Default::default(),
        };
        // The positions the player's own moves lead to, from each position.
        let mut choices: HashMap<usize, HashSet<usize>> = HashMap::new();
        for opening in openings {
            for line in &opening.lines {
                let mut position = 0;
                for (step, &node) in line.path[1..].iter().enumerate() {
                    let next = counts.follow(position, &moves_key(&[opening.san(node)]));
                    if opening.side.plays_after(step) {
                        choices.entry(position).or_default().insert(next);
                    } else {
                        counts.positions[position]
                            .played
                            .get_or_insert_with(Default::default);
                    }
                    position = next;
                }
            }
        }
        for (position, moves) in choices {
            if moves.len() > 1 {
                counts.positions[position]
                    .played
                    .get_or_insert_with(Default::default);
            }
        }
        counts
    }

    /// The position after a move in one of our Lines.
    fn follow(&mut self, position: usize, san: &str) -> usize {
        if let Some(&next) = self.positions[position].next.get(san) {
            return next;
        }
        let next = self.positions.len();
        self.positions.push(Position::default());
        self.positions[position].next.insert(san.to_owned(), next);
        next
    }

    fn add(&mut self, level: Level, game: &str) {
        self.games[level as usize] += 1;
        let mut position = 0;
        for san in moves(game) {
            let Position { next, played } = &mut self.positions[position];
            if let Some(played) = played {
                let played = &mut played[level as usize];
                match played.get_mut(san) {
                    Some(times) => *times += 1,
                    None => _ = played.insert(san.to_owned(), 1),
                }
            }
            match next.get(san) {
                Some(&next) => position = next,
                None => return,
            }
        }
    }

    /// The content of `frequencies.toml`. `source` tells where the games come
    /// from. Each position has the moves in our Lines, and the most common move.
    pub fn to_toml(&self, source: &str) -> String {
        let source = toml::Value::from(source);
        let games =
            Level::ALL.map(|level| format!("{} = {}", level.name(), self.games[level as usize]));
        let mut file = format!(
            "# Written by crates/count-moves. Count again instead of changing it by hand.\n\
             source = {source}\n\
             games = {{ {} }}\n",
            games.join(", ")
        );
        for (key, position) in self.keys() {
            let Some(played) = &position.played else {
                continue;
            };
            file += &format!("\n[positions.\"{key}\"]\n");
            for level in Level::ALL {
                let played = &played[level as usize];
                let games: u32 = played.values().sum();
                let moves: Vec<_> = position
                    .moves_to_write(played)
                    .into_iter()
                    .map(|(san, times)| format!("{} = {times}", toml_key(san)))
                    .collect();
                let name = level.name();
                let moves = moves.join(", ");
                file += &format!("{name} = {{ games = {games}, moves = {{ {moves} }} }}\n");
            }
        }
        file
    }

    /// Every position with the moves that lead to it, sorted by those moves.
    fn keys(&self) -> BTreeMap<String, &Position> {
        let mut keys = BTreeMap::new();
        let mut waiting = vec![(String::new(), 0)];
        while let Some((key, index)) = waiting.pop() {
            let position = &self.positions[index];
            let next = position.next.iter();
            waiting.extend(next.map(|(san, &next)| (after(&key, san), next)));
            keys.insert(key, position);
        }
        keys
    }

    /// The replies that beginners meet most often and our Lines do not answer.
    pub fn gaps(&self, opening: &Opening) -> Vec<Gap> {
        let mut gaps = vec![];
        // Nodes in the Opening with the position, the moves that lead there and
        // how many of 100 games come that far.
        let mut waiting = vec![(0, 0, String::new(), 100.0)];
        let mut is_reply = opening.side == trainer::Side::Black;
        while !waiting.is_empty() {
            let mut reached = vec![];
            for (node, index, key, percent) in waiting {
                let position = &self.positions[index];
                let played = position.played.as_ref().filter(|_| is_reply);
                let played = played.map(|played| &played[Level::Beginner as usize]);
                let games: u32 = played.map_or(0, |played| played.values().sum());
                let percent_after = |san: &str| match played {
                    Some(_) if games == 0 => 0.0,
                    Some(played) => {
                        let times = played.get(san).copied().unwrap_or(0);
                        percent * f64::from(times) / f64::from(games)
                    }
                    None => percent,
                };
                let mut answered = vec![];
                for &child in &opening.tree[node].children {
                    let san = moves_key(&[opening.san(child)]);
                    let next = position.next[&san];
                    reached.push((child, next, after(&key, &san), percent_after(&san)));
                    answered.push(san);
                }
                if answered.is_empty() {
                    continue;
                }
                let missing = played.into_iter().flat_map(HashMap::keys);
                let missing = missing.filter(|san| !answered.contains(san));
                gaps.extend(missing.map(|san| Gap {
                    moves: after(&key, san),
                    percent: percent_after(san),
                }));
            }
            waiting = reached;
            is_reply = !is_reply;
        }
        gaps.sort_by(|a, b| {
            let by_percent = b.percent.total_cmp(&a.percent);
            by_percent.then_with(|| a.moves.cmp(&b.moves))
        });
        gaps.truncate(MOST_GAPS);
        gaps
    }
}

impl Position {
    /// The moves in our Lines, and the most common move if it is another one.
    /// The most common come first.
    fn moves_to_write<'a>(&'a self, played: &'a HashMap<String, u32>) -> Vec<(&'a str, u32)> {
        let mut moves: Vec<_> = self
            .next
            .keys()
            .map(|san| (san.as_str(), played.get(san).copied().unwrap_or(0)))
            .collect();
        let by_times = |a: &(&str, u32), b: &(&str, u32)| b.1.cmp(&a.1).then_with(|| a.0.cmp(b.0));
        moves.sort_by(by_times);
        let highest = played.iter().map(|(san, &times)| (san.as_str(), times));
        if let Some(highest) = highest.min_by(by_times)
            && moves.first().is_none_or(|first| first.1 < highest.1)
        {
            moves.insert(0, highest);
        }
        moves
    }
}

/// The key of the position after one more move.
fn after(key: &str, san: &str) -> String {
    if key.is_empty() {
        san.to_owned()
    } else {
        format!("{key} {san}")
    }
}

/// A promotion has a sign that must be quoted.
fn toml_key(san: &str) -> String {
    if san.contains('=') {
        format!("\"{san}\"")
    } else {
        san.to_owned()
    }
}
