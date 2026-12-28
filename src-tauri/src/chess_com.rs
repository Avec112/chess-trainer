//! Reads a player's last games from Chess.com. It gives them by month, with the
//! oldest first.

use jiff::Timestamp;
use reqwest::Client;
use serde::Deserialize;
use trainer::{Account, GameResult, Side, opening_name};

use crate::{
    accounts::LookupFailure,
    games::{PlayedGame, no_connection},
};

/// The most games to count.
pub const MOST_GAMES: usize = 1000;

/// Enough games to stop at after `USUAL_MONTHS`.
const ENOUGH_GAMES: usize = 200;

/// Months with games that are looked through also when there are enough games.
const USUAL_MONTHS: usize = 12;

/// The most months to look through, so that a player with few blitz and rapid
/// games does not have to wait for all their years. Months without any games are
/// not counted.
const MOST_MONTHS: usize = 24;

/// The most months to ask for when only the newest games are wanted, so that
/// the app never asks for more however often the player does.
const MOST_NEW_MONTHS: usize = 3;

/// A game takes about 5 kB, and some play thousands in a month.
const SIZE_LIMIT: usize = 64 * 1024 * 1024;

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// Asks for one month at a time, the last one first, until `is_enough` says so
/// about the months asked for and the games in them. `report` is told how many
/// games there are.
pub async fn fetch(
    client: &Client,
    account: &Account,
    is_enough: impl Fn(usize, &[PlayedGame]) -> bool,
    report: impl Fn(usize),
) -> Result<Vec<PlayedGame>, LookupFailure> {
    // Chess.com redirects names with upper case letters. A username only has
    // characters that are safe in an address.
    let player = account.username().to_ascii_lowercase();
    let address = format!("https://api.chess.com/pub/player/{player}/games");
    let archives = get(client, &format!("{address}/archives")).await?;
    let month = |month| {
        let address = format!("{address}/{month}");
        async move { get(client, &address).await }
    };
    collect(months(&archives)?, &player, month, is_enough, report).await
}

/// Enough to count: `MOST_GAMES`, or `ENOUGH_GAMES` after `USUAL_MONTHS`.
pub fn is_enough(months: usize, games: &[PlayedGame]) -> bool {
    games.len() >= MOST_GAMES || (months >= USUAL_MONTHS && games.len() >= ENOUGH_GAMES)
}

/// Whether the months asked for have the newest games: `most_games` that ended
/// after `after`, or one that did not, since older months then have none that
/// did. However few there are, `MOST_NEW_MONTHS` are enough.
pub fn has_newest(
    months: usize,
    games: &[PlayedGame],
    after: Option<Timestamp>,
    most_games: usize,
) -> bool {
    // `None` is before every time.
    let newer = games.iter().filter(|game| game.ended_at > after).count();
    let reaches_back = |game: &PlayedGame| game.ended_at.is_some() && game.ended_at <= after;
    months >= MOST_NEW_MONTHS || newer >= most_games || games.iter().any(reaches_back)
}

async fn collect<F: Future<Output = Result<Vec<u8>, LookupFailure>>>(
    months: Vec<String>,
    player: &str,
    get_month: impl Fn(String) -> F,
    is_enough: impl Fn(usize, &[PlayedGame]) -> bool,
    report: impl Fn(usize),
) -> Result<Vec<PlayedGame>, LookupFailure> {
    let mut games = vec![];
    for (index, month) in months.into_iter().enumerate() {
        games.extend(read_month(&get_month(month).await?, player)?);
        games.truncate(MOST_GAMES);
        report(games.len());
        if is_enough(index + 1, &games) {
            break;
        }
    }
    if games.is_empty() {
        return Err(LookupFailure::NoGames);
    }
    Ok(games)
}

async fn get(client: &Client, address: &str) -> Result<Vec<u8>, LookupFailure> {
    let mut response = client.get(address).send().await.map_err(no_connection)?;
    LookupFailure::check(response.status())?;
    let mut body = vec![];
    while let Some(chunk) = response.chunk().await.map_err(no_connection)? {
        body.extend_from_slice(&chunk);
        if body.len() > SIZE_LIMIT {
            eprintln!("Chess.com sent more than {SIZE_LIMIT} bytes");
            return Err(LookupFailure::Site);
        }
    }
    Ok(body)
}

fn unreadable(error: impl std::fmt::Display) -> LookupFailure {
    eprintln!("could not read the answer from Chess.com: {error}");
    LookupFailure::Site
}

/// The addresses of the months with games.
#[derive(Deserialize)]
struct Archives {
    archives: Vec<String>,
}

/// The last months with games, such as `2026/12`, the last one first.
fn months(body: &[u8]) -> Result<Vec<String>, LookupFailure> {
    let Archives { archives } = serde_json::from_slice(body).map_err(unreadable)?;
    let last = archives.iter().rev().take(MOST_MONTHS);
    last.map(|address| {
        // Only the numbers are used, so the answer cannot send the app elsewhere.
        let mut parts = address.rsplit('/');
        let month = parts.next().and_then(|month| month.parse::<u8>().ok());
        let year = parts.next().and_then(|year| year.parse::<u16>().ok());
        match (year, month) {
            (Some(year), Some(month)) => Ok(format!("{year}/{month:02}")),
            _ => Err(unreadable(format!("no month in {address}"))),
        }
    })
    .collect()
}

#[derive(Deserialize)]
struct Month {
    games: Vec<serde_json::Value>,
}

/// The parts the app uses of a game.
#[derive(Deserialize)]
struct ChessComGame {
    rated: bool,
    time_class: String,
    /// `chess`, or the name of a variant.
    rules: String,
    /// Another position than the usual one in some events.
    initial_setup: Option<String>,
    white: ChessComPlayer,
    black: ChessComPlayer,
    /// Seconds since 1970.
    end_time: Option<i64>,
    /// Missing in some games without moves.
    #[serde(default)]
    pgn: String,
}

#[derive(Deserialize)]
struct ChessComPlayer {
    username: String,
    /// `win`, or how the player lost or drew.
    result: String,
}

/// The player's rated blitz and rapid games in a month, the last one first. A
/// game that cannot be read is left out.
fn read_month(body: &[u8], player: &str) -> Result<Vec<PlayedGame>, LookupFailure> {
    let Month { games } = serde_json::from_slice(body).map_err(unreadable)?;
    let count = games.len();
    let read: Vec<ChessComGame> = games
        .into_iter()
        .rev()
        .filter_map(|game| serde_json::from_value(game).map_err(unreadable).ok())
        .collect();
    if read.is_empty() && count > 0 {
        return Err(LookupFailure::Site);
    }
    Ok(read
        .into_iter()
        .filter_map(|game| game.played_by(player))
        .collect())
}

impl ChessComGame {
    /// `None` if it says nothing about how the player opens a serious game of
    /// chess.
    fn played_by(self, player: &str) -> Option<PlayedGame> {
        let is_usual_start = match self.initial_setup.as_deref() {
            None | Some("") => true,
            Some(setup) => setup == START,
        };
        if !self.rated
            || !matches!(self.time_class.as_str(), "blitz" | "rapid")
            || self.rules != "chess"
            || !is_usual_start
        {
            return None;
        }
        let (side, own, other) = if self.white.username.eq_ignore_ascii_case(player) {
            (Side::White, self.white, self.black)
        } else if self.black.username.eq_ignore_ascii_case(player) {
            (Side::Black, self.black, self.white)
        } else {
            return None;
        };
        let moves = moves(&self.pgn);
        Some(PlayedGame {
            side,
            opening: opening_name(&moves).map(str::to_owned),
            moves,
            result: if own.result == "win" {
                GameResult::Won
            } else if other.result == "win" {
                GameResult::Lost
            } else {
                GameResult::Drawn
            },
            ended_at: self.end_time.and_then(|at| Timestamp::from_second(at).ok()),
        })
    }
}

/// The moves in standard notation, separated by spaces, without the headers,
/// clocks, move numbers and result.
fn moves(pgn: &str) -> String {
    let text = pgn.lines().filter(|line| !line.starts_with('['));
    let text = text.collect::<Vec<_>>().join(" ");
    let mut moves = vec![];
    for part in text.split('}') {
        let (outside, _comment) = part.split_once('{').unwrap_or((part, ""));
        moves.extend(outside.split_whitespace().filter(|word| {
            let is_result = matches!(*word, "1-0" | "0-1" | "1/2-1/2" | "*");
            !word.ends_with('.') && !is_result
        }));
    }
    moves.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shortened game from Chess.com, as they were in December 2026.
    fn game(change: impl Fn(&mut serde_json::Value)) -> serde_json::Value {
        let mut game = serde_json::json!({
            "url": "https://www.chess.com/game/live/1",
            "pgn": "[Event \"Live Chess\"]\n[White \"Some-One\"]\n[Result \"1-0\"]\n\n1. e4 {[%clk 0:02:59.9]} 1... Nf6 {[%clk 0:03:00]} 2. e5 {[%clk 0:02:58]} 1-0\n",
            "time_control": "180",
            "rated": true,
            "time_class": "blitz",
            "rules": "chess",
            "initial_setup": START,
            "white": { "rating": 1500, "result": "win", "username": "Some-One" },
            "black": { "rating": 1490, "result": "resigned", "username": "Other" },
        });
        change(&mut game);
        game
    }

    fn read(games: Vec<serde_json::Value>) -> Result<Vec<PlayedGame>, LookupFailure> {
        let body = serde_json::json!({ "games": games }).to_string();
        read_month(body.as_bytes(), "some-one")
    }

    #[test]
    fn a_game_has_moves_and_a_name_without_clocks_and_numbers() {
        let games = read(vec![game(|_| {})]).unwrap();
        let expected = PlayedGame {
            side: Side::White,
            moves: "e4 Nf6 e5".into(),
            opening: Some("Alekhine Defense".into()),
            result: GameResult::Won,
            ended_at: None,
        };
        assert_eq!(games, [expected]);
        assert_eq!(moves("1. d4 d5 2. c4 *"), "d4 d5 c4");
    }

    fn ended(seconds: i64) -> serde_json::Value {
        game(|game| game["end_time"] = seconds.into())
    }

    #[test]
    fn a_game_has_the_time_it_ended_and_is_from_that_day() {
        // 11 o'clock UTC is the same date almost everywhere.
        let games = read(vec![ended(1_767_351_600)]).unwrap();
        assert_eq!(games[0].ended_at.unwrap().as_second(), 1_767_351_600);
        let day = Some(jiff::civil::date(2026, 1, 2));
        assert_eq!(games[0].as_game().played_on, day);
    }

    /// The games and months asked for, when the months have `in_months`.
    fn collected(
        in_months: &[Vec<serde_json::Value>],
        is_enough: impl Fn(usize, &[PlayedGame]) -> bool,
    ) -> (usize, usize) {
        let asked = std::cell::Cell::new(0);
        let get_month = async |month: String| {
            asked.set(asked.get() + 1);
            let games = &in_months[month.parse::<usize>().unwrap()];
            Ok(serde_json::json!({ "games": games })
                .to_string()
                .into_bytes())
        };
        let months = (0..in_months.len()).map(|month| month.to_string());
        let collecting = collect(months.collect(), "some-one", get_month, is_enough, |_| {});
        let games = tauri::async_runtime::block_on(collecting).unwrap();
        (games.len(), asked.get())
    }

    #[test]
    fn a_thousand_games_or_a_year_with_two_hundred_are_enough() {
        let counted = |per_month| collected(&vec![vec![game(|_| {}); per_month]; 24], is_enough);
        assert_eq!(counted(300), (1000, 4), "the most games");
        assert_eq!(counted(30), (360, 12), "a year with enough");
        assert_eq!(counted(17), (204, 12), "just enough");
        assert_eq!(counted(10), (200, 20), "more months until enough");
        assert_eq!(counted(5), (120, 24), "all months asked for");
    }

    /// The games and months asked for when the 3 newest games after a time are
    /// wanted. Each month has games that ended at the given times, the last
    /// month first.
    fn newest(in_months: &[&[i64]], after: Option<i64>) -> (usize, usize) {
        let after = after.map(|after| Timestamp::from_second(after).unwrap());
        let in_months: Vec<Vec<_>> = in_months
            .iter()
            .map(|month| month.iter().map(|&at| ended(at)).collect())
            .collect();
        collected(&in_months, |months, games| {
            has_newest(months, games, after, 3)
        })
    }

    #[test]
    fn older_months_are_left_alone_when_the_newest_games_are_found() {
        let months: [&[i64]; 4] = [&[400, 410], &[300, 310], &[200, 210], &[150]];
        assert_eq!(newest(&months, Some(100)), (4, 2), "enough new games");
        assert_eq!(newest(&months, None), (4, 2), "nothing gone through yet");
        assert_eq!(newest(&months, Some(400)), (2, 1), "a game that is not new");
        assert_eq!(newest(&months, Some(410)), (2, 1), "nothing new");
        let few: [&[i64]; 5] = [&[400], &[], &[300], &[200], &[150]];
        assert_eq!(newest(&few, Some(100)), (2, 3), "never a fourth month");
        assert_eq!(newest(&few, None), (2, 3), "also the first time");
    }

    #[test]
    fn a_game_without_the_time_it_ended_is_neither_new_nor_old() {
        let undated = read(vec![game(|_| {})]).unwrap();
        let at = Timestamp::from_second(100).ok();
        assert!(!has_newest(1, &undated, None, 1));
        assert!(!has_newest(1, &undated, at, 1));
        let dated = read(vec![ended(100)]).unwrap();
        assert!(has_newest(1, &dated, None, 1), "new");
        assert!(has_newest(1, &dated, at, 1), "not new: the same time");
        assert!(!has_newest(1, &dated, None, 2));
    }

    #[test]
    fn the_result_is_seen_from_the_players_side_and_the_last_game_is_first() {
        let games = read(vec![
            game(|game| {
                game["white"]["result"] = "agreed".into();
                game["black"]["result"] = "agreed".into();
            }),
            game(|game| {
                game["white"]["username"] = "Other".into();
                game["black"]["username"] = "SOME-ONE".into();
            }),
        ]);
        let seen: Vec<_> = games.unwrap().iter().map(|g| (g.side, g.result)).collect();
        assert_eq!(
            seen,
            [
                (Side::Black, GameResult::Lost),
                (Side::White, GameResult::Drawn)
            ]
        );
    }

    #[test]
    fn only_rated_blitz_and_rapid_games_of_usual_chess_count() {
        for (field, value) in [
            ("rated", serde_json::json!(false)),
            ("time_class", "bullet".into()),
            ("time_class", "daily".into()),
            ("rules", "chess960".into()),
            ("initial_setup", "8/8/8/8/8/8/8/K1k5 w - - 0 1".into()),
        ] {
            let games = read(vec![game(|game| game[field] = value.clone())]);
            assert_eq!(games, Ok(vec![]), "{field}: {value}");
        }
        let rapid = game(|game| {
            game["time_class"] = "rapid".into();
            game.as_object_mut().unwrap().remove("initial_setup");
        });
        assert_eq!(read(vec![rapid]).unwrap().len(), 1);
    }

    #[test]
    fn an_unreadable_game_does_not_hide_the_others() {
        let nonsense = || serde_json::json!({ "nonsense": true });
        assert_eq!(read(vec![nonsense(), game(|_| {})]).unwrap().len(), 1);
        assert_eq!(read(vec![nonsense()]), Err(LookupFailure::Site));
        assert_eq!(read(vec![]), Ok(vec![]));
        assert_eq!(read_month(b"<html>", "a"), Err(LookupFailure::Site));
    }

    #[test]
    fn the_last_months_come_first_and_only_their_numbers_are_used() {
        let months_of = |archives: &[String]| {
            months(
                serde_json::json!({ "archives": archives })
                    .to_string()
                    .as_bytes(),
            )
        };
        let address = |month: usize| {
            format!(
                "https://elsewhere.test/{}/{:02}",
                2020 + month / 12,
                month % 12 + 1
            )
        };
        let all: Vec<_> = (0..30).map(address).collect();
        let found = months_of(&all).unwrap();
        assert_eq!((found.len(), found[0].as_str()), (MOST_MONTHS, "2022/06"));
        assert_eq!(months_of(&[]), Ok(vec![]));
        assert_eq!(
            months_of(&["https://api.chess.com/pub/x".into()]),
            Err(LookupFailure::Site)
        );
    }

    /// Run it by hand: `cargo test -p chess-trainer -- --ignored`. The name
    /// belongs to a grandmaster who plays a lot of blitz.
    #[test]
    #[ignore = "asks Chess.com on the network"]
    fn chess_com_gives_games() {
        tauri::async_runtime::block_on(async {
            let client = crate::accounts::client_builder("test").build().unwrap();
            let account = |name| Account::new(trainer::Site::ChessCom, name).unwrap();
            let hikaru = account("Hikaru");
            let games = fetch(&client, &hikaru, is_enough, |_| {}).await.unwrap();
            assert_eq!(games.len(), MOST_GAMES);
            let named = games.iter().filter(|game| game.opening.is_some()).count();
            assert!(named > 950, "{named}");
            let unknown = fetch(&client, &account("zzqqxxnotauser99"), is_enough, |_| {}).await;
            assert_eq!(unknown, Err(LookupFailure::UnknownAccount));
        });
    }
}
