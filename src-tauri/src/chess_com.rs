//! Reads a player's last games from Chess.com. It gives them by month, with the
//! oldest first.

use jiff::Timestamp;
use reqwest::Client;
use serde::Deserialize;
use trainer::{Account, GameResult, Side, Speed, opening_name};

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
    let months = months(client, account).await?;
    let get_month = async |listed: String| month(client, account, &listed).await;
    collect(months, get_month, is_enough, report).await
}

/// Every month Chess.com lists for the player, written `2026-12`, the newest
/// first.
pub async fn months(client: &Client, account: &Account) -> Result<Vec<String>, LookupFailure> {
    listed_months(&get(client, &format!("{}/archives", address(account))).await?)
}

/// The rated games of usual chess in a month, at every Speed, the newest first.
pub async fn month(
    client: &Client,
    account: &Account,
    month: &str,
) -> Result<Vec<PlayedGame>, LookupFailure> {
    let address = format!("{}/{}", address(account), month.replace('-', "/"));
    read_month(&get(client, &address).await?, account.username())
}

/// Where the player's games are. Chess.com redirects names with upper case
/// letters. A username only has characters that are safe in an address.
fn address(account: &Account) -> String {
    let player = account.username().to_ascii_lowercase();
    format!("https://api.chess.com/pub/player/{player}/games")
}

/// Enough to count: `MOST_GAMES`, or `ENOUGH_GAMES` after `USUAL_MONTHS`.
pub fn is_enough(months: usize, games: &[PlayedGame]) -> bool {
    games.len() >= MOST_GAMES || (months >= USUAL_MONTHS && games.len() >= ENOUGH_GAMES)
}

/// What Your Games counts: the blitz and rapid games of the months.
async fn collect<F: Future<Output = Result<Vec<PlayedGame>, LookupFailure>>>(
    months: Vec<String>,
    get_month: impl Fn(String) -> F,
    is_enough: impl Fn(usize, &[PlayedGame]) -> bool,
    report: impl Fn(usize),
) -> Result<Vec<PlayedGame>, LookupFailure> {
    let mut games = vec![];
    for (index, month) in months.into_iter().take(MOST_MONTHS).enumerate() {
        let played = get_month(month).await?.into_iter();
        games.extend(played.filter(|game| matches!(game.speed, Speed::Blitz | Speed::Rapid)));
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

/// The months with games, such as `2026-12`, the newest first.
fn listed_months(body: &[u8]) -> Result<Vec<String>, LookupFailure> {
    let Archives { archives } = serde_json::from_slice(body).map_err(unreadable)?;
    let newest_first = archives.iter().rev();
    newest_first
        .map(|address| {
            // Only the numbers are used, so the answer cannot send the app elsewhere.
            let mut parts = address.rsplit('/');
            let month = parts.next().and_then(|month| month.parse::<u8>().ok());
            let year = parts.next().and_then(|year| year.parse::<u16>().ok());
            match (year, month) {
                (Some(year), Some(month)) => Ok(format!("{year}-{month:02}")),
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

/// The player's rated games of usual chess in a month, the last one first. A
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
        let speed = Speed::from_name(&self.time_class)?;
        if !self.rated || self.rules != "chess" || !is_usual_start {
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
            speed,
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
            speed: Speed::Blitz,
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
            read(games.clone())
        };
        let months = (0..in_months.len()).map(|month| month.to_string());
        let collecting = collect(months.collect(), get_month, is_enough, |_| {});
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
        let more = vec![vec![game(|_| {})]; 30];
        assert_eq!(collected(&more, |_, _| false), (24, 24), "no month more");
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
        let count = |game: serde_json::Value| {
            let get_month = async |_| read(vec![game.clone()]);
            let collecting = collect(vec!["a".into()], get_month, |_, _| false, |_| {});
            tauri::async_runtime::block_on(collecting).map(|games| games.len())
        };
        for (field, value) in [
            ("rated", serde_json::json!(false)),
            ("time_class", "bullet".into()),
            ("time_class", "daily".into()),
            ("rules", "chess960".into()),
            ("initial_setup", "8/8/8/8/8/8/8/K1k5 w - - 0 1".into()),
        ] {
            let left_out = count(game(|game| game[field] = value.clone()));
            assert_eq!(left_out, Err(LookupFailure::NoGames), "{field}: {value}");
        }
        let rapid = game(|game| {
            game["time_class"] = "rapid".into();
            game.as_object_mut().unwrap().remove("initial_setup");
        });
        assert_eq!(count(rapid), Ok(1));
    }

    #[test]
    fn a_game_has_the_speed_chess_com_gives_it() {
        let of = |time_class: &str| {
            let games = read(vec![game(|game| game["time_class"] = time_class.into())]);
            games
                .unwrap()
                .iter()
                .map(|game| game.speed)
                .collect::<Vec<_>>()
        };
        assert_eq!(of("bullet"), [Speed::Bullet]);
        assert_eq!(of("blitz"), [Speed::Blitz]);
        assert_eq!(of("rapid"), [Speed::Rapid]);
        assert_eq!(of("daily"), [Speed::Daily]);
        assert_eq!(of("hyper"), []);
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
    fn every_month_is_listed_with_the_newest_first() {
        let months_of = |archives: &[String]| {
            listed_months(
                serde_json::json!({ "archives": archives })
                    .to_string()
                    .as_bytes(),
            )
        };
        let address = |month: &str| format!("https://elsewhere.test/{month}");
        assert_eq!(
            months_of(&["2025/11", "2026/01"].map(address)),
            Ok(vec!["2026-01".into(), "2025-11".into()])
        );
        let all: Vec<_> = (0..30)
            .map(|month| address(&format!("{}/{:02}", 2020 + month / 12, month % 12 + 1)))
            .collect();
        let found = months_of(&all).unwrap();
        assert_eq!((found.len(), found[0].as_str()), (30, "2022-06"));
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

    #[test]
    #[ignore = "asks Chess.com on the network"]
    fn chess_com_gives_the_months_and_a_month() {
        tauri::async_runtime::block_on(async {
            let client = crate::accounts::client_builder("test").build().unwrap();
            let hikaru = Account::new(trainer::Site::ChessCom, "Hikaru").unwrap();
            let listed = months(&client, &hikaru).await.unwrap();
            assert!(listed.len() > 100, "{}", listed.len());
            assert!(
                listed.is_sorted_by(|newer, older| newer > older),
                "{listed:?}"
            );
            let games = month(&client, &hikaru, "2025-06").await.unwrap();
            let has = |speed| games.iter().any(|game| game.speed == speed);
            assert!(has(Speed::Bullet) && has(Speed::Blitz), "{}", games.len());
            assert!(games.iter().all(|game| game.ended_at.is_some()));
        });
    }
}
