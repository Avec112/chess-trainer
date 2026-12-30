//! Reads a player's last games from Chess.com. It gives them by month, with the
//! oldest first.

use jiff::Timestamp;
use reqwest::{
    Client, Response, StatusCode,
    header::{ETAG, IF_NONE_MATCH},
};
use serde::{Deserialize, Deserializer, de::Error};
use trainer::{Account, Ending, FetchedGame, GameResult, Side, Speed, opening_name};

use crate::{accounts::LookupFailure, games::no_connection};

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
    is_enough: impl Fn(usize, &[FetchedGame]) -> bool,
    report: impl Fn(usize),
) -> Result<Vec<FetchedGame>, LookupFailure> {
    let months = months(client, account).await?;
    let get_month = async |listed: String| get_month(client, account, &listed).await;
    collect(months, get_month, is_enough, report).await
}

/// Every month Chess.com lists for the player, written `2026-12`, the newest
/// first.
pub async fn months(client: &Client, account: &Account) -> Result<Vec<String>, LookupFailure> {
    listed_months(&get(client, &format!("{}/archives", address(account))).await?)
}

/// What Chess.com says about a month.
#[derive(Debug, PartialEq, Eq)]
pub enum MonthAnswer {
    /// It is as it was when it had the `ETag` it was asked for with.
    Unchanged,
    /// The rated games of usual chess, at every Speed, the newest first.
    Games {
        games: Vec<FetchedGame>,
        etag: Option<String>,
    },
}

/// The games of a month, unless it still has the `ETag`.
pub async fn month(
    client: &Client,
    account: &Account,
    month: &str,
    etag: Option<&str>,
) -> Result<MonthAnswer, LookupFailure> {
    let address = format!("{}/{}", address(account), month.replace('-', "/"));
    let mut request = client.get(address);
    if let Some(etag) = etag {
        request = request.header(IF_NONE_MATCH, etag);
    }
    let response = request.send().await.map_err(no_connection)?;
    if is_unchanged(response.status())? {
        return Ok(MonthAnswer::Unchanged);
    }
    let etag = response.headers().get(ETAG);
    let etag = etag.and_then(|etag| Some(etag.to_str().ok()?.to_owned()));
    let games = read_month(&read_body(response).await?, account.username())?;
    Ok(MonthAnswer::Games { games, etag })
}

/// The games of a month, whatever is known of it.
pub async fn get_month(
    client: &Client,
    account: &Account,
    listed: &str,
) -> Result<Vec<FetchedGame>, LookupFailure> {
    match month(client, account, listed, None).await? {
        MonthAnswer::Games { games, .. } => Ok(games),
        MonthAnswer::Unchanged => Err(unreadable("nothing to compare with")),
    }
}

/// Only for a request with an `ETag`. To all others, "not modified" is a failure.
fn is_unchanged(status: StatusCode) -> Result<bool, LookupFailure> {
    if status == StatusCode::NOT_MODIFIED {
        return Ok(true);
    }
    LookupFailure::check(status)?;
    Ok(false)
}

/// Where the player's games are. Chess.com redirects names with upper case
/// letters. A username only has characters that are safe in an address.
fn address(account: &Account) -> String {
    let player = account.username().to_ascii_lowercase();
    format!("https://api.chess.com/pub/player/{player}/games")
}

/// Enough to count: `MOST_GAMES`, or `ENOUGH_GAMES` after `USUAL_MONTHS`.
pub fn is_enough(months: usize, games: &[FetchedGame]) -> bool {
    games.len() >= MOST_GAMES || (months >= USUAL_MONTHS && games.len() >= ENOUGH_GAMES)
}

/// What Your Games counts: the blitz and rapid games of the months.
async fn collect<F: Future<Output = Result<Vec<FetchedGame>, LookupFailure>>>(
    months: Vec<String>,
    get_month: impl Fn(String) -> F,
    is_enough: impl Fn(usize, &[FetchedGame]) -> bool,
    report: impl Fn(usize),
) -> Result<Vec<FetchedGame>, LookupFailure> {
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
    let response = client.get(address).send().await.map_err(no_connection)?;
    LookupFailure::check(response.status())?;
    read_body(response).await
}

async fn read_body(mut response: Response) -> Result<Vec<u8>, LookupFailure> {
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
    #[serde(deserialize_with = "read_address")]
    url: String,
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

/// The player can open it, so it must not lead elsewhere.
fn read_address<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let address = String::deserialize(deserializer)?;
    if !address.starts_with("https://www.chess.com/") {
        return Err(D::Error::custom(format!("not on Chess.com: {address}")));
    }
    Ok(address)
}

#[derive(Deserialize)]
struct ChessComPlayer {
    username: String,
    /// `win`, or how the player lost or drew.
    result: String,
    /// After the game.
    rating: Option<u32>,
}

/// The player's rated games of usual chess in a month, the last one first. A
/// game that cannot be read is left out.
fn read_month(body: &[u8], player: &str) -> Result<Vec<FetchedGame>, LookupFailure> {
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
    /// `None` if it is no rated game of usual chess, or Chess.com does not say
    /// when it ended.
    fn played_by(self, player: &str) -> Option<FetchedGame> {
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
        let ended_at = Timestamp::from_second(self.end_time?).ok()?;
        let ending = |loser: &ChessComPlayer| match loser.result.as_str() {
            "checkmated" => Ending::Checkmate,
            "resigned" => Ending::Resignation,
            "timeout" => Ending::Time,
            "abandoned" => Ending::Left,
            _ => Ending::Other,
        };
        let (result, ending) = if own.result == "win" {
            (GameResult::Won, ending(&other))
        } else if other.result == "win" {
            (GameResult::Lost, ending(&own))
        } else {
            (GameResult::Drawn, Ending::Other)
        };
        let moves = moves(&self.pgn);
        Some(FetchedGame {
            address: self.url,
            ended_at,
            ending,
            rating: own.rating,
            opponent_rating: other.rating,
            side,
            speed,
            opening: opening_name(&moves).map(str::to_owned),
            moves,
            result,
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
            "end_time": 100,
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

    fn read(games: Vec<serde_json::Value>) -> Result<Vec<FetchedGame>, LookupFailure> {
        let body = serde_json::json!({ "games": games }).to_string();
        read_month(body.as_bytes(), "some-one")
    }

    #[test]
    fn a_game_has_moves_and_a_name_without_clocks_and_numbers() {
        let games = read(vec![game(|_| {})]).unwrap();
        let expected = FetchedGame {
            address: "https://www.chess.com/game/live/1".into(),
            ended_at: Timestamp::from_second(100).unwrap(),
            speed: Speed::Blitz,
            side: Side::White,
            result: GameResult::Won,
            ending: Ending::Resignation,
            rating: Some(1500),
            opponent_rating: Some(1490),
            opening: Some("Alekhine Defense".into()),
            moves: "e4 Nf6 e5".into(),
        };
        assert_eq!(games, [expected]);
        assert_eq!(moves("1. d4 d5 2. c4 *"), "d4 d5 c4");
    }

    #[test]
    fn a_game_has_the_time_it_ended_and_is_from_that_day() {
        // 11 o'clock UTC is the same date almost everywhere.
        let games = read(vec![game(|game| game["end_time"] = 1_767_351_600.into())]).unwrap();
        assert_eq!(games[0].ended_at.as_second(), 1_767_351_600);
        let day = Some(jiff::civil::date(2026, 1, 2));
        assert_eq!(crate::games::as_game(&games[0]).played_on, day);
        let undated = game(|game| game["end_time"] = serde_json::Value::Null);
        assert_eq!(read(vec![undated]), Ok(vec![]));
    }

    #[test]
    fn a_chess_com_game_ends_as_the_loser_did() {
        for (result, ending) in [
            ("checkmated", Ending::Checkmate),
            ("resigned", Ending::Resignation),
            ("timeout", Ending::Time),
            ("abandoned", Ending::Left),
            ("lose", Ending::Other),
        ] {
            let won = game(|game| game["black"]["result"] = result.into());
            let lost = game(|game| {
                game["white"]["result"] = result.into();
                game["black"]["result"] = "win".into();
            });
            let games = read(vec![won, lost]).unwrap();
            let ends: Vec<_> = games.iter().map(|it| (it.result, it.ending)).collect();
            let expected = [(GameResult::Lost, ending), (GameResult::Won, ending)];
            assert_eq!(ends, expected, "{result}");
        }
        let drawn = game(|game| {
            game["white"]["result"] = "timevsinsufficient".into();
            game["black"]["result"] = "timevsinsufficient".into();
        });
        let drawn = &read(vec![drawn]).unwrap()[0];
        assert_eq!(
            (drawn.result, drawn.ending),
            (GameResult::Drawn, Ending::Other)
        );
    }

    #[test]
    fn a_rating_on_chess_com_is_as_it_stands() {
        let ratings = |game| {
            let game = read(vec![game]).unwrap().remove(0);
            (game.rating, game.opponent_rating)
        };
        assert_eq!(ratings(game(|_| {})), (Some(1500), Some(1490)));
        let without = game(|game| {
            game["white"].as_object_mut().unwrap().remove("rating");
        });
        assert_eq!(ratings(without), (None, Some(1490)));
    }

    #[test]
    fn a_game_has_its_address() {
        for address in [
            "https://www.chess.com.elsewhere.test/game/live/1",
            "http://www.chess.com/game/live/1",
            "",
        ] {
            let elsewhere = game(|game| game["url"] = address.into());
            assert_eq!(read(vec![elsewhere]), Err(LookupFailure::Site), "{address}");
        }
    }

    #[test]
    fn a_month_that_is_not_changed_has_no_games_to_read() {
        assert_eq!(is_unchanged(StatusCode::NOT_MODIFIED), Ok(true));
        assert_eq!(is_unchanged(StatusCode::OK), Ok(false));
        assert_eq!(
            is_unchanged(StatusCode::TOO_MANY_REQUESTS),
            Err(LookupFailure::TooManyRequests)
        );
        // Nothing else is asked for in a way that allows it.
        assert_eq!(
            LookupFailure::check(StatusCode::NOT_MODIFIED),
            Err(LookupFailure::Site)
        );
    }

    /// The games and months asked for, when the months have `in_months`.
    fn collected(
        in_months: &[Vec<serde_json::Value>],
        is_enough: impl Fn(usize, &[FetchedGame]) -> bool,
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
            let newest = &months(&client, &hikaru).await.unwrap()[0];
            let first = month(&client, &hikaru, newest, None).await.unwrap();
            let MonthAnswer::Games { etag, .. } = first else {
                panic!("asked for without an ETag");
            };
            let again = month(&client, &hikaru, newest, etag.as_deref()).await;
            assert_eq!(again, Ok(MonthAnswer::Unchanged), "{etag:?}");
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
            let first = month(&client, &hikaru, "2025-06", None).await.unwrap();
            let MonthAnswer::Games { games, etag } = first else {
                panic!("asked for without an ETag");
            };
            let has = |speed| games.iter().any(|game| game.speed == speed);
            assert!(has(Speed::Bullet) && has(Speed::Blitz), "{}", games.len());
            assert!(games.iter().all(|game| game.rating.is_some()));
            let again = month(&client, &hikaru, "2025-06", etag.as_deref()).await;
            assert_eq!(again, Ok(MonthAnswer::Unchanged), "{etag:?}");
        });
    }
}
