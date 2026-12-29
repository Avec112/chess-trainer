//! How the player's own games relate to the Openings.

use std::collections::{BTreeMap, HashMap, HashSet};

use cozy_chess::{Board, util};
use jiff::{ToSpan, civil::Date};
use serde::{Deserialize, Serialize};

use crate::{
    Account, Opening, RegisterGroup, Side,
    content::{position_key, position_text},
};

/// The fewest games to give advice from, and to show results from.
pub(crate) const FEWEST_FOR_ADVICE: u32 = 20;

/// The fewest games in an opening to say that it is worth focus.
const FEWEST_FOR_FOCUS: u32 = 5;

/// The most pieces of advice of each kind.
const MOST_ADVICE: usize = 3;

/// A finished game, as a site gives it.
#[derive(Debug, Clone, Copy)]
pub struct Game<'a> {
    /// The Side the player had.
    pub side: Side,
    /// The moves in standard notation, separated by spaces.
    pub moves: &'a str,
    /// What Lichess calls the opening. See `opening_name`.
    pub opening: Option<&'a str>,
    pub result: GameResult,
    /// The day it ended where the player is, if the site says.
    pub played_on: Option<Date>,
}

/// How the game ended for the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GameResult {
    Won,
    Drawn,
    Lost,
}

impl GameResult {
    const ALL: [Self; 3] = [Self::Won, Self::Drawn, Self::Lost];

    /// The name it is stored under.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Won => "won",
            Self::Drawn => "drawn",
            Self::Lost => "lost",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|result| result.name() == name)
    }
}

/// Which games the player learns from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Period {
    #[default]
    #[serde(rename = "last-3-months")]
    LastThreeMonths,
    #[serde(rename = "last-12-months")]
    LastTwelveMonths,
    #[serde(rename = "all")]
    All,
}

impl Period {
    const ALL_PERIODS: [Self; 3] = [Self::LastThreeMonths, Self::LastTwelveMonths, Self::All];

    /// The name it is stored under, the same as in the UI.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::LastThreeMonths => "last-3-months",
            Self::LastTwelveMonths => "last-12-months",
            Self::All => "all",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL_PERIODS
            .into_iter()
            .find(|period| period.name() == name)
    }

    /// The one to use when this has too few games.
    pub(crate) fn longer(self) -> Option<Self> {
        match self {
            Self::LastThreeMonths => Some(Self::LastTwelveMonths),
            Self::LastTwelveMonths => Some(Self::All),
            Self::All => None,
        }
    }

    /// The first month in the period, so that it covers at least so many whole
    /// months. `None` for all games, also those without a month.
    pub(crate) fn since(self, today: Date) -> Option<String> {
        let months = match self {
            Self::LastThreeMonths => 3,
            Self::LastTwelveMonths => 12,
            Self::All => return None,
        };
        Some(month_of(today.saturating_sub(months.months())))
    }
}

/// As it is stored, such as "2026-12".
fn month_of(day: Date) -> String {
    format!("{:04}-{:02}", day.year(), day.month())
}

/// What games are counted as.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Topic {
    /// An Opening in the app, by its id, and which move left its Lines. Moves by
    /// White and Black are counted from 1. `None` if the game followed a Line to
    /// its end, or ended first.
    Taught { id: String, left_at: Option<usize> },
    /// The game did not reach any Opening in the app through its Lines. The app
    /// may still have one by that name. It is unknown if the site gives none.
    Missing {
        name: Option<String>,
        /// Whether the player had White.
        is_white: bool,
        first_move: String,
    },
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Results {
    pub won: u32,
    pub drawn: u32,
    pub lost: u32,
}

impl Results {
    fn games(self) -> u32 {
        self.won + self.drawn + self.lost
    }

    fn add(&mut self, other: Self) {
        self.won += other.won;
        self.drawn += other.drawn;
        self.lost += other.lost;
    }

    /// A draw is half a win. `None` when there are too few games to tell.
    fn score_percent(self) -> Option<u32> {
        let games = self.games();
        (games >= FEWEST_FOR_ADVICE)
            .then(|| (100 * (2 * self.won + self.drawn) + games) / (2 * games))
    }
}

impl From<GameResult> for Results {
    fn from(result: GameResult) -> Self {
        let mut results = Self::default();
        match result {
            GameResult::Won => results.won = 1,
            GameResult::Drawn => results.drawn = 1,
            GameResult::Lost => results.lost = 1,
        }
        results
    }
}

/// A move by the player that left the Lines of an Opening.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct Departure {
    pub(crate) opening_id: String,
    /// The last position in the Lines, as `position_text`.
    pub(crate) position: String,
    /// What the player played there, in standard notation.
    pub(crate) san: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Departures {
    /// The day of each game. Only the number after learning is stored.
    pub(crate) days: Vec<Option<Date>>,
    /// The games with the same Side that had the position, whatever they played.
    pub(crate) reached: u32,
}

/// How many games there are of each kind in each month. Only the month is kept
/// of when a game was played, and it is `None` if unknown. Nothing that is
/// stored tells one game from another. It does not depend on the player's Level
/// or Amount.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameCounts {
    pub(crate) topics: BTreeMap<(Topic, Option<String>), Results>,
    pub(crate) departures: BTreeMap<(Departure, Option<String>), Departures>,
}

impl GameCounts {
    pub(crate) fn games(&self) -> u32 {
        self.topics.values().map(|results| results.games()).sum()
    }

    pub(crate) fn games_without_month(&self) -> u32 {
        let unknown = self.topics.iter().filter(|((_, month), _)| month.is_none());
        unknown.map(|(_, results)| results.games()).sum()
    }

    /// The games of the months from `since` on, without departures, which are
    /// read from storage. All games if `since` is `None`.
    pub(crate) fn since(&self, since: Option<&str>) -> Self {
        let mut topics = self.topics.clone();
        if let Some(since) = since {
            topics.retain(|(_, month), _| month.as_deref().is_some_and(|month| month >= since));
        }
        Self {
            topics,
            ..Self::default()
        }
    }

    /// Adds the games of another Account.
    pub fn add(&mut self, other: &Self) {
        for (topic, &results) in &other.topics {
            self.topics.entry(topic.clone()).or_default().add(results);
        }
        for (departure, more) in &other.departures {
            let known = self.departures.entry(departure.clone()).or_default();
            known.days.extend(&more.days);
            known.reached += more.reached;
        }
    }

    pub(crate) fn count<'a>(
        openings: &[Opening],
        games: impl IntoIterator<Item = Game<'a>>,
    ) -> Self {
        let books: Vec<_> = openings.iter().map(Book::new).collect();
        let mut counts = Self::default();
        let mut reached: HashMap<(bool, u64, Option<String>), u32> = HashMap::new();
        let mut keys = BTreeMap::new();
        for game in games {
            let Some((topic, boards)) = topic(&books, &game) else {
                continue;
            };
            let is_white = game.side == Side::White;
            let month = game.played_on.map(month_of);
            for board in &boards[..boards.len() - 1] {
                if game.side.is_to_move(board) {
                    let key = (is_white, position_key(board), month.clone());
                    *reached.entry(key).or_default() += 1;
                }
            }
            if let Topic::Taught {
                id,
                left_at: Some(step),
            } = &topic
                && game.side.plays_after(step - 1)
                && let Some(san) = game.moves.split_whitespace().nth(step - 1)
            {
                let board = &boards[step - 1];
                let departure = Departure {
                    opening_id: id.clone(),
                    position: position_text(board),
                    san: san.to_owned(),
                };
                let key = (departure, month.clone());
                keys.insert(key.clone(), (is_white, position_key(board), month.clone()));
                let departures = counts.departures.entry(key).or_default();
                departures.days.push(game.played_on);
            }
            counts
                .topics
                .entry((topic, month))
                .or_default()
                .add(game.result.into());
        }
        for (departure, departures) in &mut counts.departures {
            departures.reached = reached[&keys[departure]];
        }
        counts
    }
}

/// Raise it when a change to how games are recognised makes stored counts outdated.
const RULE: u32 = 1;

/// Identifies what games are counted with: the moves of the Openings, and how
/// games are recognised. Texts do not count.
pub(crate) fn counted_with(openings: &[Opening]) -> String {
    let mut all = RULE.to_string();
    for opening in openings {
        all += &format!("\n{} {:?} {}", opening.id, opening.side, opening.shows);
        for line in &opening.lines {
            all.push('\n');
            for &node in &line.path[1..] {
                all += opening.san(node);
                all.push(' ');
            }
        }
    }
    // FNV-1a, since the hash of the standard library may change with its version.
    let hash = all.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });
    format!("{hash:016x}")
}

/// The positions in an Opening, so that games are recognised also when they
/// reach them through another order of moves.
struct Book<'a> {
    opening: &'a Opening,
    /// Whether a Line goes on after each position.
    goes_on: HashMap<u64, bool>,
    /// The Opening's typical position.
    typical: u64,
    /// The positions after the player's moves that do not lead to the typical one,
    /// such as when the opponent answers another way.
    aside: HashSet<u64>,
    /// The positions after the opponent's moves that do not lead to it.
    replies: HashSet<u64>,
    /// The length of the longest Line, in moves by White and Black.
    longest: usize,
}

impl<'a> Book<'a> {
    fn new(opening: &'a Opening) -> Self {
        let mut goes_on = HashMap::new();
        let mut typical = 0;
        let mut aside = HashSet::new();
        let mut replies = HashSet::new();
        let to_typical = &opening.lines[0].path[..=opening.shows];
        for (index, line) in opening.lines.iter().enumerate() {
            let mut board = Board::default();
            for (step, &node) in line.path.iter().enumerate() {
                if step > 0 {
                    let played = util::parse_san_move(&board, opening.san(node))
                        .expect("moves are checked when content is loaded");
                    board.play(played);
                }
                let key = position_key(&board);
                *goes_on.entry(key).or_insert(false) |= step < line.end();
                if step > 0 && !to_typical.contains(&node) {
                    if opening.side.plays_after(step - 1) {
                        aside.insert(key);
                    } else {
                        replies.insert(key);
                    }
                }
                if index == 0 && step == opening.shows {
                    typical = key;
                }
            }
        }
        Self {
            opening,
            goes_on,
            typical,
            aside,
            replies,
            longest: opening
                .lines
                .iter()
                .map(|line| line.end())
                .max()
                .unwrap_or(0),
        }
    }

    /// How surely the game is in the Opening, and which move leaves its Lines.
    /// `None` if the game is not in the Opening. `positions` are those after
    /// each move, with the starting position first.
    fn follow(&self, positions: &[u64]) -> Option<(Reached, Option<usize>)> {
        let positions = &positions[..positions.len().min(self.longest + 1)];
        let typical = positions.iter().position(|&key| key == self.typical);
        let aside = || positions.iter().rposition(|key| self.aside.contains(key));
        let reached = typical
            .map(Reached::Typical)
            .or_else(|| aside().map(Reached::Aside))?;
        let last = positions
            .iter()
            .rposition(|key| self.goes_on.contains_key(key))?;
        // As White, one move is not enough: every game with 1. e4 would be in an
        // Opening about the replies to it, whatever Black replies.
        if last < 2 && self.opening.side == Side::White {
            return None;
        }
        let has_next = last + 1 < positions.len();
        let left_at = (has_next && self.goes_on[&positions[last]]).then_some(last + 1);
        Some((reached, left_at))
    }
}

/// Where a game reaches an Opening. A greater one says more about the game.
#[derive(PartialEq, PartialOrd)]
enum Reached {
    /// The last move by the player in Lines without the typical position.
    Aside(usize),
    /// The move that leads to the typical position.
    Typical(usize),
}

/// Also the positions of the game, as far as an opening can go. `None` if the
/// game cannot be read, or ended before both had moved.
fn topic(books: &[Book], game: &Game) -> Option<(Topic, Vec<Board>)> {
    let longest = books.iter().map(|book| book.longest).max().unwrap_or(0);
    let mut board = Board::default();
    let mut boards = vec![board.clone()];
    // The rest of the game has nothing to say about the opening.
    for san in game.moves.split_whitespace().take(longest.max(2)) {
        board.play(util::parse_san_move(&board, san).ok()?);
        boards.push(board.clone());
    }
    let positions: Vec<_> = boards.iter().map(position_key).collect();
    if positions.len() < 3 {
        return None;
    }
    let mut found: Option<(Reached, Topic)> = None;
    for book in books.iter().filter(|book| book.opening.side == game.side) {
        if let Some((reached, left_at)) = book.follow(&positions)
            && found.as_ref().is_none_or(|(latest, _)| reached > *latest)
        {
            let id = book.opening.id.clone();
            found = Some((reached, Topic::Taught { id, left_at }));
        }
    }
    let found = found
        .map(|(_, topic)| topic)
        .or_else(|| left_at_once(books, game.side, &positions));
    let missing = || Topic::Missing {
        name: game.opening.map(main_name),
        is_white: game.side == Side::White,
        first_move: game
            .moves
            .split_whitespace()
            .next()
            .unwrap_or("")
            .to_owned(),
    };
    Some((found.unwrap_or_else(missing), boards))
}

/// The Opening the player left by not answering the opponent's move as its Lines
/// do. `None` if the Lines of several Openings have that move, since the player
/// may have been in any of them.
fn left_at_once(books: &[Book], side: Side, positions: &[u64]) -> Option<Topic> {
    let books = || books.iter().filter(|book| book.opening.side == side);
    let last = positions
        .iter()
        .rposition(|key| books().any(|book| book.goes_on.contains_key(key)))?;
    let mut with_it = books().filter(|book| book.goes_on.contains_key(&positions[last]));
    let book = with_it.next()?;
    let is_only = with_it.next().is_none();
    (is_only && book.replies.contains(&positions[last])).then(|| Topic::Taught {
        id: book.opening.id.clone(),
        left_at: (last + 1 < positions.len()).then_some(last + 1),
    })
}

/// The name without variations, and without whether a gambit was accepted.
fn main_name(name: &str) -> String {
    let main = name.split(':').next().unwrap_or(name).trim();
    let main = main
        .strip_suffix(" Accepted")
        .or_else(|| main.strip_suffix(" Declined"))
        .unwrap_or(main);
    main.to_owned()
}

/// What the player's games tell them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameReport {
    /// All games that could be read.
    pub games: u32,
    /// Whether there are enough games to give advice.
    pub has_advice: bool,
    /// What to train, the most frequent first.
    pub focus: Vec<Focus>,
    /// Openings the player has started to learn, but that never occur.
    pub less_important: Vec<UnusedOpening>,
    /// Every opening in the games, the most frequent first.
    pub openings: Vec<OpeningInGames>,
}

/// The report on the player's games, and which games it is made from.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YourGames {
    pub accounts: Vec<CountedAccount>,
    pub report: GameReport,
    /// The period the player chose.
    pub period: Period,
    /// The period of the report, longer if the chosen one has too few games.
    pub used_period: Period,
    /// Games counted before months were stored, or without a known one.
    pub games_without_month: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CountedAccount {
    pub account: Account,
    pub games: u32,
    /// `None` if its games are not counted yet.
    pub counted_days_ago: Option<i32>,
    /// Whether its games were counted with other Openings than the app has now.
    pub is_outdated: bool,
}

impl CountedAccount {
    pub(crate) fn new(
        account: Account,
        stored: Option<&StoredCounts>,
        today: Date,
        counted_with: &str,
    ) -> Self {
        Self {
            account,
            games: stored.map_or(0, |stored| stored.counts.games()),
            counted_days_ago: stored
                .map(|stored| (today - stored.counted_on).get_days())
                // The clock of the computer may have been set back.
                .map(|days| days.max(0)),
            is_outdated: stored
                .is_some_and(|stored| stored.counted_with.as_deref() != Some(counted_with)),
        }
    }
}

/// The counts of one Account, from the day its games were looked up.
pub(crate) struct StoredCounts {
    pub(crate) counted_on: Date,
    /// See `counted_with`. `None` if counted before it was stored.
    pub(crate) counted_with: Option<String>,
    pub(crate) counts: GameCounts,
}

/// Something that is worth training.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Focus {
    /// An Opening in the app whose Lines the player often leaves.
    Taught {
        id: String,
        name: String,
        games: u32,
        /// How many times the player left the Lines before the opponent.
        left: u32,
        /// The move where that happens most often, as players number moves.
        move_number: usize,
        /// The Line to start with. `None` if there is something to practise.
        line_to_learn: Option<String>,
    },
    /// An opening the app lacks for that Side, but that is common in the games.
    Missing {
        name: String,
        side: Side,
        games: u32,
        /// All games the player had with this Side.
        of_games: u32,
        /// The other Side, if the app has the opening for that one.
        taught_for: Option<Side>,
    },
}

impl Focus {
    fn games(&self) -> u32 {
        match self {
            Self::Taught { games, .. } | Self::Missing { games, .. } => *games,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct UnusedOpening {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct OpeningInGames {
    /// `None` if the app lacks the opening for this Side.
    pub id: Option<String>,
    pub name: String,
    /// The Side the player had.
    pub side: Side,
    pub group: RegisterGroup,
    /// The other Side, if the app has the opening for that one only.
    pub taught_for: Option<Side>,
    pub games: u32,
    /// Games where the player left the Lines first. Always 0 if the app lacks
    /// the opening.
    pub left_by_player: u32,
    pub left_by_opponent: u32,
    pub results: Results,
    /// `None` when there are too few games to tell.
    pub score_percent: Option<u32>,
}

/// What the Trainer knows about the player's training in an Opening.
pub(crate) struct Training {
    pub is_started: bool,
    /// The first Line to learn in the Opening.
    pub first_line: String,
}

/// The games of one opening, added up.
struct Total {
    shown: OpeningInGames,
    /// How often the player left the Lines at each move.
    left_at: BTreeMap<usize, u32>,
}

impl GameReport {
    pub(crate) fn new(
        openings: &[Opening],
        counts: &GameCounts,
        training: impl Fn(&Opening) -> Training,
    ) -> Self {
        let mut totals: Vec<Total> = vec![];
        let mut games = 0;
        let mut as_white = 0;
        for ((topic, _), &results) in &counts.topics {
            let (shown, left_at) = match topic {
                Topic::Taught { id, left_at } => {
                    // The Opening may be gone in a later version of the app.
                    let Some(opening) = openings.iter().find(|opening| opening.id == *id) else {
                        continue;
                    };
                    (Some(OpeningInGames::taught(opening)), *left_at)
                }
                Topic::Missing {
                    name,
                    is_white,
                    first_move,
                } => {
                    let (side, group) = match (is_white, first_move.as_str()) {
                        (true, _) => (Side::White, RegisterGroup::White),
                        (false, "e4") => (Side::Black, RegisterGroup::BlackVsE4),
                        (false, "d4") => (Side::Black, RegisterGroup::BlackVsD4),
                        (false, _) => (Side::Black, RegisterGroup::BlackVsOther),
                    };
                    if name.is_none() && side == Side::White {
                        as_white += results.games();
                    }
                    let shown = name.as_ref().map(|name| {
                        let mut same = openings.iter().filter(|opening| opening.name == *name);
                        match same.clone().find(|opening| opening.side == side) {
                            Some(opening) => OpeningInGames::taught(opening),
                            None => OpeningInGames {
                                taught_for: same.next().map(|opening| opening.side),
                                ..OpeningInGames::new(None, name.clone(), side, group)
                            },
                        }
                    });
                    (shown, None)
                }
            };
            games += results.games();
            let Some(shown) = shown else { continue };
            if shown.side == Side::White {
                as_white += results.games();
            }
            let known = totals.iter().position(|total| {
                let other = &total.shown;
                (&other.id, &other.name, other.side, other.group)
                    == (&shown.id, &shown.name, shown.side, shown.group)
            });
            let index = known.unwrap_or_else(|| {
                totals.push(Total {
                    shown,
                    left_at: BTreeMap::new(),
                });
                totals.len() - 1
            });
            totals[index].add(results, left_at);
        }
        // The sort is stable, so equal ones keep the same order every time.
        totals.sort_by_key(|total| std::cmp::Reverse(total.shown.games));
        let of_games = |side| match side {
            Side::White => as_white,
            Side::Black => games - as_white,
        };

        let has_advice = games >= FEWEST_FOR_ADVICE;
        let mut focus = vec![];
        let mut less_important = vec![];
        if has_advice {
            let advice = totals.iter().filter_map(|total| {
                let opening = openings
                    .iter()
                    .find(|opening| Some(&opening.id) == total.shown.id.as_ref());
                match opening {
                    Some(opening) => total.taught_focus(&training(opening)),
                    None => total.missing_focus(of_games(total.shown.side)),
                }
            });
            focus = advice.take(MOST_ADVICE).collect();
            debug_assert!(focus.is_sorted_by_key(|focus| std::cmp::Reverse(focus.games())));
            let played: HashSet<_> = totals.iter().filter_map(|t| t.shown.id.as_ref()).collect();
            less_important = openings
                .iter()
                // Without games with that Side, nothing is known about it.
                .filter(|opening| of_games(opening.side) >= FEWEST_FOR_ADVICE)
                .filter(|opening| !played.contains(&opening.id) && training(opening).is_started)
                .map(|opening| UnusedOpening {
                    id: opening.id.clone(),
                    name: opening.name.clone(),
                })
                .take(MOST_ADVICE)
                .collect();
        }
        Self {
            games,
            has_advice,
            focus,
            less_important,
            openings: totals.into_iter().map(|total| total.shown).collect(),
        }
    }
}

impl OpeningInGames {
    fn taught(opening: &Opening) -> Self {
        let id = Some(opening.id.clone());
        Self::new(id, opening.name.clone(), opening.side, opening.group)
    }

    fn new(id: Option<String>, name: String, side: Side, group: RegisterGroup) -> Self {
        Self {
            id,
            name,
            side,
            group,
            taught_for: None,
            games: 0,
            left_by_player: 0,
            left_by_opponent: 0,
            results: Results::default(),
            score_percent: None,
        }
    }
}

impl Total {
    fn add(&mut self, results: Results, left_at: Option<usize>) {
        self.shown.results.add(results);
        self.shown.games = self.shown.results.games();
        self.shown.score_percent = self.shown.results.score_percent();
        let Some(step) = left_at else { return };
        if self.shown.side.plays_after(step - 1) {
            self.shown.left_by_player += results.games();
            *self.left_at.entry(step).or_default() += results.games();
        } else {
            self.shown.left_by_opponent += results.games();
        }
    }

    fn taught_focus(&self, training: &Training) -> Option<Focus> {
        let OpeningInGames {
            id,
            name,
            games,
            left_by_player: left,
            ..
        } = &self.shown;
        if *games < FEWEST_FOR_FOCUS || left * 3 < *games {
            return None;
        }
        // The earliest of those that are equally common.
        let (&step, _) = self
            .left_at
            .iter()
            .max_by_key(|&(&step, &times)| (times, std::cmp::Reverse(step)))?;
        Some(Focus::Taught {
            id: id.clone()?,
            name: name.clone(),
            games: *games,
            left: *left,
            move_number: step.div_ceil(2),
            line_to_learn: (!training.is_started).then(|| training.first_line.clone()),
        })
    }

    fn missing_focus(&self, of_games: u32) -> Option<Focus> {
        let games = self.shown.games;
        (games >= FEWEST_FOR_FOCUS && games * 10 >= of_games).then(|| Focus::Missing {
            name: self.shown.name.clone(),
            side: self.shown.side,
            games,
            of_games,
            taught_for: self.shown.taught_for,
        })
    }
}
