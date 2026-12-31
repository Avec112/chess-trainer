//! How the player's own games relate to the Openings.

use std::collections::{BTreeMap, HashMap, HashSet};

use cozy_chess::{Board, util};
use jiff::{Zoned, civil::Date, tz::TimeZone};
use serde::Serialize;

use crate::{
    Account, FetchedGame, Opening, RegisterGroup, Selection, Side,
    content::{position_key, position_text},
    fetching::{CHECK_WAIT, Known, OLDER_WAIT, opens_in, zone_of},
    turning_point::day,
};

/// The fewest games to give advice from, and to show results from.
pub(crate) const FEWEST_FOR_ADVICE: u32 = 20;

/// The fewest games in an opening to give advice about it.
const FEWEST_IN_OPENING_FOR_ADVICE: u32 = 5;

/// The most pieces of advice of each kind.
const MOST_ADVICE: usize = 3;

/// A finished game, as a site gives it.
#[derive(Debug, Clone, Copy)]
pub struct Game<'a> {
    /// The Side the player had.
    pub side: Side,
    /// The moves in standard notation, separated by spaces.
    pub moves: &'a str,
    /// What the site calls the opening. See `opening_name`.
    pub opening: Option<&'a str>,
    pub result: GameResult,
    /// The day it ended where the player is, if it matters.
    pub played_on: Option<Date>,
}

impl<'a> Game<'a> {
    pub(crate) fn new(game: &'a FetchedGame, zone: &TimeZone) -> Self {
        Self {
            side: game.side,
            moves: &game.moves,
            opening: game.opening.as_deref(),
            result: game.result,
            played_on: Some(game.ended_at.to_zoned(zone.clone()).date()),
        }
    }
}

/// How the game ended for the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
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

impl Topic {
    /// The one in the app, also when only the name says so.
    fn opening<'o>(&self, openings: &'o [Opening]) -> Option<&'o Opening> {
        openings.iter().find(|opening| match self {
            Self::Taught { id, .. } => opening.id == *id,
            Self::Missing { name, is_white, .. } => {
                name.as_ref() == Some(&opening.name) && *is_white == (opening.side == Side::White)
            }
        })
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Results {
    pub won: u32,
    pub drawn: u32,
    pub lost: u32,
}

impl Results {
    pub(crate) fn games(self) -> u32 {
        self.won + self.drawn + self.lost
    }

    pub(crate) fn add(&mut self, other: Self) {
        self.won += other.won;
        self.drawn += other.drawn;
        self.lost += other.lost;
    }

    pub(crate) fn subtract(&mut self, other: Self) {
        self.won -= other.won;
        self.drawn -= other.drawn;
        self.lost -= other.lost;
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

/// How many games there are of each kind. It does not depend on the player's
/// Level or Amount.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct GameCounts {
    topics: BTreeMap<Topic, Results>,
    /// The day of each game.
    pub(crate) departures: BTreeMap<Departure, Vec<Option<Date>>>,
}

impl GameCounts {
    pub(crate) fn count<'a>(
        openings: &[Opening],
        games: impl IntoIterator<Item = Game<'a>>,
    ) -> Self {
        Self::of(sort(openings, games).iter().flatten())
    }

    pub(crate) fn of<'s, 'a: 's>(sorted: impl IntoIterator<Item = &'s Sorted<'a>>) -> Self {
        let mut counts = Self::default();
        for sorted in sorted {
            if let Some(departure) = &sorted.departure {
                let days = counts.departures.entry(departure.clone()).or_default();
                days.push(sorted.game.played_on);
            }
            let results = counts.topics.entry(sorted.topic.clone()).or_default();
            results.add(sorted.game.result.into());
        }
        counts
    }
}

/// A game and what it is counted as.
pub(crate) struct Sorted<'a> {
    pub(crate) game: Game<'a>,
    topic: Topic,
    /// `None` if the player did not leave the Lines first.
    departure: Option<Departure>,
}

impl Sorted<'_> {
    /// The Opening it is in by the rules of Your Games, also when only the name
    /// says so.
    pub(crate) fn opening<'o>(&self, openings: &'o [Opening]) -> Option<&'o Opening> {
        self.topic.opening(openings)
    }

    pub(crate) fn left_by_player(&self) -> bool {
        self.departure.is_some()
    }
}

/// Reads the moves, which takes almost all the time. Gives one for each game, in
/// the same order, so that the caller knows which Account it is of. `None` for
/// one that cannot be read.
pub(crate) fn sort<'a>(
    openings: &[Opening],
    games: impl IntoIterator<Item = Game<'a>>,
) -> Vec<Option<Sorted<'a>>> {
    let books: Vec<_> = openings.iter().map(Book::new).collect();
    let sorted = games.into_iter().map(|game| {
        let (topic, boards) = topic(&books, &game)?;
        let departure = if let Topic::Taught {
            id,
            left_at: Some(step),
        } = &topic
            && game.side.plays_after(step - 1)
            && let Some(san) = game.moves.split_whitespace().nth(step - 1)
        {
            Some(Departure {
                opening_id: id.clone(),
                position: position_text(&boards[step - 1]),
                san: san.to_owned(),
            })
        } else {
            None
        };
        Some(Sorted {
            game,
            topic,
            departure,
        })
    });
    sorted.collect()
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
    pub advice: Vec<OpeningAdvice>,
    /// Openings the player has started to learn, but that never occur.
    pub less_important: Vec<UnusedOpening>,
    /// Every opening in the games, the most frequent first.
    pub openings: Vec<OpeningInGames>,
}

/// The report on the games of the Selection, and what is kept.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YourGames {
    /// Every Account, ticked in the Selection or not.
    pub accounts: Vec<KeptAccount>,
    pub selection: Selection,
    /// The first month with games of the ticked Accounts, written `2024-03`.
    /// `None` until it is known.
    pub first_month: Option<String>,
    pub this_month: String,
    pub report: GameReport,
}

/// What is kept of the games of an Account.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeptAccount {
    pub account: Account,
    /// In the unbroken period, at every Speed.
    pub games: usize,
    /// The first day of the unbroken period, `2026-01-30`. `None` until fetched.
    pub kept_from: Option<String>,
    /// `None` until fetched, and if the clock has been set back since.
    pub checked_days_ago: Option<i32>,
    pub is_kept_up_to_date: bool,
    pub can_fetch_older: bool,
    /// Whole minutes until it is allowed again, 0 if it is now.
    pub check_opens_in: i64,
    pub older_opens_in: i64,
}

impl KeptAccount {
    pub(crate) fn new(account: Account, known: &Known, games: usize, now: &Zoned) -> Self {
        let (site, at) = (account.site(), now.timestamp());
        let kept_from = known.kept_from(at);
        let checked_at = known.checked_at.filter(|&checked_at| checked_at <= at);
        let days_since = |day: Date| (now.date() - day).get_days();
        Self {
            account,
            games,
            kept_from: kept_from.map(|from| day(from, &zone_of(site, now.time_zone()))),
            checked_days_ago: checked_at
                .map(|at| days_since(at.to_zoned(now.time_zone().clone()).date())),
            is_kept_up_to_date: known.is_kept_up_to_date,
            can_fetch_older: known.has_older(site, now),
            check_opens_in: opens_in(known.tried_at, CHECK_WAIT, at),
            older_opens_in: opens_in(known.older_at, OLDER_WAIT, at),
        }
    }
}

/// Something that is worth training.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum OpeningAdvice {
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

impl OpeningAdvice {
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
        for (topic, &results) in &counts.topics {
            let opening = topic.opening(openings);
            let (shown, left_at) = match topic {
                Topic::Taught { left_at, .. } => {
                    let opening = opening.expect("the games were counted with these Openings");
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
                    let shown = name.as_ref().map(|name| match opening {
                        Some(opening) => OpeningInGames::taught(opening),
                        None => OpeningInGames {
                            taught_for: openings
                                .iter()
                                .find(|opening| opening.name == *name)
                                .map(|opening| opening.side),
                            ..OpeningInGames::new(None, name.clone(), side, group)
                        },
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
        let mut advice = vec![];
        let mut less_important = vec![];
        if has_advice {
            let worth_training = totals.iter().filter_map(|total| {
                let opening = openings
                    .iter()
                    .find(|opening| Some(&opening.id) == total.shown.id.as_ref());
                match opening {
                    Some(opening) => total.taught_advice(&training(opening)),
                    None => total.missing_advice(of_games(total.shown.side)),
                }
            });
            advice = worth_training.take(MOST_ADVICE).collect();
            debug_assert!(advice.is_sorted_by_key(|one| std::cmp::Reverse(one.games())));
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
            advice,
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

    /// Whether the player leaves its Lines first so often that it is worth
    /// training.
    pub(crate) fn is_often_left(&self) -> bool {
        self.games >= FEWEST_IN_OPENING_FOR_ADVICE && self.left_by_player * 3 >= self.games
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

    fn taught_advice(&self, training: &Training) -> Option<OpeningAdvice> {
        let OpeningInGames {
            id,
            name,
            games,
            left_by_player: left,
            ..
        } = &self.shown;
        if !self.shown.is_often_left() {
            return None;
        }
        // The earliest of those that are equally common.
        let (&step, _) = self
            .left_at
            .iter()
            .max_by_key(|&(&step, &times)| (times, std::cmp::Reverse(step)))?;
        Some(OpeningAdvice::Taught {
            id: id.clone()?,
            name: name.clone(),
            games: *games,
            left: *left,
            move_number: step.div_ceil(2),
            line_to_learn: (!training.is_started).then(|| training.first_line.clone()),
        })
    }

    fn missing_advice(&self, of_games: u32) -> Option<OpeningAdvice> {
        let games = self.shown.games;
        (games >= FEWEST_IN_OPENING_FOR_ADVICE && games * 10 >= of_games).then(|| {
            OpeningAdvice::Missing {
                name: self.shown.name.clone(),
                side: self.shown.side,
                games,
                of_games,
                taught_for: self.shown.taught_for,
            }
        })
    }
}
