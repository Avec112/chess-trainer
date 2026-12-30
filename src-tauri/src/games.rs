//! Fetches the last games of the player's Accounts when they ask for it. The games
//! are thrown away once they are counted.

use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use jiff::{Timestamp, tz::TimeZone};
use reqwest::{Client, header::ACCEPT};
use serde::{Deserialize, Deserializer, Serialize, de::Error};
use tauri::{AppHandle, State, ipc::Channel};
use tokio::{pin, select, sync::Notify};
use trainer::{
    Account, Ending, FetchedGame, Game, GameResult, LichessAsk, Side, Site, Speed, YourGames,
};

use crate::{
    Failure, SharedTrainer,
    accounts::{LookupFailure, client_builder},
    chess_com, logged_failure,
    sites::Sites,
    with_trainer,
};

/// The most games to fetch for each Account on Lichess. For Chess.com, see
/// `chess_com`.
const MOST_GAMES: usize = 200;

/// How long a site may be silent. All the games may take longer.
const SILENCE_LIMIT: Duration = Duration::from_secs(30);

/// Far more than `MOST_GAMES` take, which is about 1 kB each. Turning Points can
/// ask for more games than that, see `Trainer::lichess_ask`.
const SIZE_LIMIT: usize = 4 * 1024 * 1024;

/// Whether games are being fetched, and how to stop it.
#[derive(Default)]
pub struct GameSearch(Mutex<Option<Arc<Notify>>>);

impl GameSearch {
    /// `None` if a search is running already.
    pub fn start(&self) -> Option<Running<'_>> {
        let mut running = self.lock();
        if running.is_some() {
            return None;
        }
        let cancel = Arc::new(Notify::new());
        *running = Some(cancel.clone());
        Some(Running {
            search: self,
            cancel,
        })
    }

    pub fn cancel(&self) {
        if let Some(cancel) = &*self.lock() {
            cancel.notify_one();
        }
    }

    fn lock(&self) -> MutexGuard<'_, Option<Arc<Notify>>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// A search in progress. Another can start when it is dropped.
pub struct Running<'a> {
    search: &'a GameSearch,
    pub cancel: Arc<Notify>,
}

impl Drop for Running<'_> {
    fn drop(&mut self) {
        *self.search.lock() = None;
    }
}

/// How far the search has come.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    account: Account,
    games: usize,
    most_games: usize,
}

/// How it went for one Account. Its counts are stored if nothing failed.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameLookup {
    pub account: Account,
    pub failure: Option<LookupFailure>,
}

#[tauri::command]
pub fn your_games(trainer: SharedTrainer) -> Result<YourGames, Failure> {
    with_trainer(&trainer, |trainer| trainer.your_games())
}

/// Fetches and counts the games of every Account, one at a time.
/// Accounts that were not reached before the player cancelled are left out.
#[tauri::command]
pub async fn count_games(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    sites: State<'_, Sites>,
    search: State<'_, GameSearch>,
    on_progress: Channel<Progress>,
) -> Result<Vec<GameLookup>, Failure> {
    let running = search
        .start()
        .ok_or_else(|| logged_failure("games are being fetched already"))?;
    let accounts = with_trainer(&trainer, |trainer| trainer.accounts())?;
    let client = client(&app)?;
    let fetch = |account: Account| fetch(&client, account, &on_progress);
    let save = |account: &Account, games: &[FetchedGame]| {
        with_trainer(&trainer, |trainer| {
            let counts = trainer.count_games(games.iter().map(as_game));
            trainer.save_game_counts(account, &counts)
        })
    };
    let cancelled = running.cancel.notified();
    count_all(accounts, &sites, Instant::now, cancelled, fetch, save).await
}

/// The client that games and the Engine are fetched with. It gives up when a
/// site is silent.
pub fn client(app: &AppHandle) -> Result<Client, Failure> {
    client_builder(&app.package_info().version.to_string())
        .connect_timeout(SILENCE_LIMIT)
        .read_timeout(SILENCE_LIMIT)
        .build()
        .map_err(logged_failure)
}

/// Stops the search in progress, if there is one.
#[tauri::command]
pub fn cancel_counting(search: State<GameSearch>) {
    search.cancel();
}

/// Accounts that were not reached before `cancelled` are left out.
async fn count_all<F: Future<Output = Result<Vec<FetchedGame>, LookupFailure>>>(
    accounts: Vec<Account>,
    sites: &Sites,
    now: impl Fn() -> Instant,
    cancelled: impl Future<Output = ()>,
    fetch: impl Fn(Account) -> F,
    save: impl Fn(&Account, &[FetchedGame]) -> Result<(), Failure>,
) -> Result<Vec<GameLookup>, Failure> {
    pin!(cancelled);
    let mut lookups = vec![];
    for account in accounts {
        let games = select! {
            biased;
            () = &mut cancelled => break,
            games = sites.to(account.site()).ask(&now, fetch(account.clone())) => games,
        };
        let failure = match games {
            Ok(games) => {
                save(&account, &games)?;
                None
            }
            Err(failure) => Some(failure),
        };
        lookups.push(GameLookup { account, failure });
    }
    Ok(lookups)
}

async fn fetch(
    client: &Client,
    account: Account,
    on_progress: &Channel<Progress>,
) -> Result<Vec<FetchedGame>, LookupFailure> {
    let most_games = match account.site() {
        Site::Lichess => MOST_GAMES,
        Site::ChessCom => chess_com::MOST_GAMES,
    };
    let report = |games| {
        // The search goes on even if its progress cannot be shown.
        let _ = on_progress.send(Progress {
            account: account.clone(),
            games,
            most_games,
        });
    };
    report(0);
    match account.site() {
        Site::Lichess => fetch_from_lichess(client, &account, &your_games_ask(), report)
            .await
            .and_then(with_games),
        Site::ChessCom => chess_com::fetch(client, &account, chess_com::is_enough, report).await,
    }
}

pub fn no_connection(error: reqwest::Error) -> LookupFailure {
    eprintln!("could not fetch games: {error}");
    LookupFailure::NoConnection
}

/// What Your Games asks Lichess for.
fn your_games_ask() -> LichessAsk {
    LichessAsk {
        speeds: vec![Speed::Blitz, Speed::Rapid],
        since: None,
        until: None,
        most_games: MOST_GAMES,
    }
}

/// The games of an answer. That there are none is a failure to the player.
fn with_games(answer: LichessAnswer) -> Result<Vec<FetchedGame>, LookupFailure> {
    if answer.games.is_empty() {
        return Err(LookupFailure::NoGames);
    }
    Ok(answer.games)
}

/// What Lichess answered when it was asked for games.
#[derive(Debug, PartialEq, Eq)]
pub struct LichessAnswer {
    pub games: Vec<FetchedGame>,
    /// Every game Lichess sent, also those left out.
    pub lines: usize,
    /// When the first of them started.
    pub oldest_start: Option<Timestamp>,
}

/// The newest of the player's games that `ask` is about, the last one first.
pub async fn fetch_from_lichess(
    client: &Client,
    account: &Account,
    ask: &LichessAsk,
    report: impl Fn(usize),
) -> Result<LichessAnswer, LookupFailure> {
    let request = client
        .get(address(account, ask))
        .header(ACCEPT, "application/x-ndjson");
    let mut response = request.send().await.map_err(no_connection)?;
    LookupFailure::check(response.status())?;
    let mut reader = GameReader::new(account);
    while let Some(chunk) = response.chunk().await.map_err(no_connection)? {
        reader.push(&chunk)?;
        report(reader.lines);
    }
    reader.finish()
}

/// A username only has characters that are safe in an address.
fn address(account: &Account, ask: &LichessAsk) -> String {
    let speeds: Vec<_> = ask
        .speeds
        .iter()
        .map(|speed| match speed {
            Speed::Bullet => "ultraBullet,bullet",
            Speed::Daily => "correspondence",
            speed => speed.name(),
        })
        .collect();
    // Lichess goes by when a game started, in milliseconds.
    let time = |name: &str, at: Option<Timestamp>| {
        at.map_or_else(String::new, |at| format!("&{name}={}", at.as_millisecond()))
    };
    format!(
        "https://lichess.org/api/games/user/{}?max={}&rated=true&perfType={}&opening=true{}{}",
        account.username(),
        ask.most_games,
        speeds.join(","),
        time("since", ask.since),
        time("until", ask.until),
    )
}

/// The game as Your Games counts it.
pub fn as_game(game: &FetchedGame) -> Game<'_> {
    Game {
        side: game.side,
        moves: &game.moves,
        opening: game.opening.as_deref(),
        result: game.result,
        // The player's date then, as the app's clock gives today.
        played_on: Some(game.ended_at.to_zoned(TimeZone::system()).date()),
    }
}

/// Reads games as they arrive, one on each line.
struct GameReader {
    /// The player's id on Lichess: the username in lower case.
    player: String,
    unfinished_line: Vec<u8>,
    size: usize,
    /// All lines so far, also those that are left out.
    lines: usize,
    unreadable: usize,
    oldest_start: Option<Timestamp>,
    games: Vec<FetchedGame>,
}

impl GameReader {
    fn new(account: &Account) -> Self {
        Self {
            player: account.username().to_ascii_lowercase(),
            unfinished_line: vec![],
            size: 0,
            lines: 0,
            unreadable: 0,
            oldest_start: None,
            games: vec![],
        }
    }

    fn push(&mut self, chunk: &[u8]) -> Result<(), LookupFailure> {
        self.size += chunk.len();
        if self.size > SIZE_LIMIT {
            eprintln!("Lichess sent more than {SIZE_LIMIT} bytes");
            return Err(LookupFailure::Site);
        }
        let mut parts = chunk.split(|&byte| byte == b'\n');
        self.unfinished_line
            .extend_from_slice(parts.next().unwrap_or_default());
        for part in parts {
            self.read_line();
            self.unfinished_line.extend_from_slice(part);
        }
        Ok(())
    }

    fn read_line(&mut self) {
        let line = std::mem::take(&mut self.unfinished_line);
        if line.trim_ascii().is_empty() {
            return;
        }
        self.lines += 1;
        match serde_json::from_slice::<LichessGame>(&line) {
            Ok(game) => {
                let start = game
                    .created_at
                    .and_then(|at| Timestamp::from_millisecond(at).ok());
                self.oldest_start = self.oldest_start.into_iter().chain(start).min();
                self.games.extend(game.played_by(&self.player));
            }
            Err(error) => {
                eprintln!("could not read a game from Lichess: {error}");
                self.unreadable += 1;
            }
        }
    }

    fn finish(mut self) -> Result<LichessAnswer, LookupFailure> {
        self.read_line();
        if self.games.is_empty() && self.unreadable > 0 {
            return Err(LookupFailure::Site);
        }
        Ok(LichessAnswer {
            games: self.games,
            lines: self.lines,
            oldest_start: self.oldest_start,
        })
    }
}

/// The parts the app uses of a game on Lichess.
#[derive(Deserialize)]
struct LichessGame {
    #[serde(deserialize_with = "read_id")]
    id: String,
    variant: String,
    status: String,
    speed: String,
    players: LichessPlayers,
    /// Missing when nobody won.
    winner: Option<Side>,
    opening: Option<LichessOpening>,
    /// Milliseconds since 1970, as is `last_move_at`.
    #[serde(rename = "createdAt")]
    created_at: Option<i64>,
    #[serde(rename = "lastMoveAt")]
    last_move_at: Option<i64>,
    /// Missing when nobody moved.
    #[serde(default)]
    moves: String,
}

/// The id becomes part of an address, so nothing else may get through.
fn read_id<'de, D: Deserializer<'de>>(deserializer: D) -> Result<String, D::Error> {
    let id = String::deserialize(deserializer)?;
    if id.is_empty() || !id.bytes().all(|byte| byte.is_ascii_alphanumeric()) {
        return Err(D::Error::custom(format!("no game has the id {id:?}")));
    }
    Ok(id)
}

#[derive(Deserialize)]
struct LichessPlayers {
    white: LichessPlayer,
    black: LichessPlayer,
}

/// Has no user if the account is closed.
#[derive(Deserialize)]
struct LichessPlayer {
    user: Option<LichessUser>,
    /// Before the game.
    rating: Option<i32>,
    #[serde(rename = "ratingDiff")]
    rating_diff: Option<i32>,
}

impl LichessPlayer {
    /// After the game. `None` if Lichess leaves out how it changed.
    fn rating_after(&self) -> Option<u32> {
        let after = self.rating?.checked_add(self.rating_diff?)?;
        u32::try_from(after).ok()
    }
}

#[derive(Deserialize)]
struct LichessUser {
    id: String,
}

#[derive(Deserialize)]
struct LichessOpening {
    name: String,
}

impl LichessGame {
    /// `None` if it is no finished game of usual chess, or Lichess does not say
    /// when it ended.
    fn played_by(self, player: &str) -> Option<FetchedGame> {
        let is_player = |side: &LichessPlayer| side.user.as_ref().is_some_and(|u| u.id == player);
        let side = if is_player(&self.players.white) {
            Side::White
        } else if is_player(&self.players.black) {
            Side::Black
        } else {
            return None;
        };
        let has_no_result = matches!(
            self.status.as_str(),
            "aborted" | "noStart" | "unknownFinish" | "cheat"
        );
        if self.variant != "standard" || (self.winner.is_none() && has_no_result) {
            return None;
        }
        let ended_at = Timestamp::from_millisecond(self.last_move_at?).ok()?;
        let speed = match self.speed.as_str() {
            "ultraBullet" | "bullet" => Speed::Bullet,
            "blitz" => Speed::Blitz,
            "rapid" => Speed::Rapid,
            "classical" => Speed::Classical,
            "correspondence" => Speed::Daily,
            _ => return None,
        };
        let ending = match self.status.as_str() {
            _ if self.winner.is_none() => Ending::Other,
            "mate" => Ending::Checkmate,
            "resign" => Ending::Resignation,
            "outoftime" => Ending::Time,
            // Not the clock: one of them left.
            "timeout" => Ending::Left,
            _ => Ending::Other,
        };
        let (own, other) = match side {
            Side::White => (&self.players.white, &self.players.black),
            Side::Black => (&self.players.black, &self.players.white),
        };
        Some(FetchedGame {
            address: format!("https://lichess.org/{}", self.id),
            ended_at,
            side,
            speed,
            ending,
            rating: own.rating_after(),
            opponent_rating: other.rating_after(),
            moves: self.moves,
            opening: self.opening.map(|opening| opening.name),
            result: match self.winner {
                Some(winner) if winner == side => GameResult::Won,
                Some(_) => GameResult::Lost,
                None => GameResult::Drawn,
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        future::{pending, ready},
    };

    use super::*;

    /// Shortened answers from Lichess, as they were in December 2026.
    const WON: &str = r#"{"id":"a1B2c3D4","rated":true,"createdAt":1000,"lastMoveAt":5000,"variant":"standard","speed":"rapid","status":"resign","players":{"white":{"user":{"name":"Other","id":"other"},"rating":1698,"ratingDiff":-6},"black":{"user":{"name":"Some_One","id":"some_one"},"rating":1833,"ratingDiff":6}},"winner":"black","opening":{"eco":"B30","name":"Sicilian Defense: Old Sicilian","ply":4},"moves":"e4 c5 Nf3 Nc6"}"#;
    const LOST: &str = r#"{"id":"b","createdAt":2000,"lastMoveAt":6000,"variant":"standard","speed":"blitz","status":"mate","players":{"white":{"user":{"id":"some_one"}},"black":{"user":{"id":"other"}}},"winner":"black","moves":"e4 b6"}"#;
    const DRAWN: &str = r#"{"id":"c","createdAt":3000,"lastMoveAt":7000,"variant":"standard","speed":"blitz","status":"draw","players":{"white":{"user":{"id":"some_one"}},"black":{}},"opening":{"eco":"C50","name":"Italian Game"},"moves":"e4 e5"}"#;
    const UNFINISHED: &str = r#"{"id":"d","createdAt":4000,"variant":"standard","speed":"blitz","status":"aborted","players":{"white":{"user":{"id":"some_one"}},"black":{"user":{"id":"other"}}},"moves":"e4 e5"}"#;
    const VARIANT: &str = r#"{"id":"e","createdAt":500,"lastMoveAt":900,"variant":"chess960","speed":"blitz","status":"mate","players":{"white":{"user":{"id":"some_one"}},"black":{"user":{"id":"other"}}},"winner":"white","moves":"e4 e5"}"#;

    fn account(username: &str) -> Account {
        Account::new(Site::Lichess, username).unwrap()
    }

    fn read(body: &str, chunk_size: usize) -> Result<Vec<FetchedGame>, LookupFailure> {
        let mut reader = GameReader::new(&account("Some_One"));
        for chunk in body.as_bytes().chunks(chunk_size) {
            reader.push(chunk)?;
        }
        reader.finish().and_then(with_games)
    }

    fn answer(body: &str) -> Result<LichessAnswer, LookupFailure> {
        let mut reader = GameReader::new(&account("Some_One"));
        reader.push(body.as_bytes())?;
        reader.finish()
    }

    fn at(milliseconds: i64) -> Timestamp {
        Timestamp::from_millisecond(milliseconds).unwrap()
    }

    #[test]
    fn a_game_ended_with_its_last_move_and_is_from_that_day() {
        // 11 o'clock UTC is the same date almost everywhere.
        let dated = WON.replace("5000", "1767351600123");
        let games = read(&dated, 100).unwrap();
        assert_eq!(games[0].ended_at, at(1_767_351_600_123));
        let day = Some(jiff::civil::date(2026, 1, 2));
        assert_eq!(as_game(&games[0]).played_on, day);
        let undated = WON.replace(r#""lastMoveAt":5000,"#, "");
        assert_eq!(answer(&undated).unwrap().games, []);
    }

    #[test]
    fn games_are_read_however_they_are_split() {
        let body = [WON, LOST, DRAWN].join("\n");
        let won = FetchedGame {
            address: "https://lichess.org/a1B2c3D4".into(),
            ended_at: at(5000),
            speed: Speed::Rapid,
            side: Side::Black,
            result: GameResult::Won,
            ending: Ending::Resignation,
            rating: Some(1839),
            opponent_rating: Some(1692),
            opening: Some("Sicilian Defense: Old Sicilian".into()),
            moves: "e4 c5 Nf3 Nc6".into(),
        };
        let lost = FetchedGame {
            address: "https://lichess.org/b".into(),
            ended_at: at(6000),
            speed: Speed::Blitz,
            side: Side::White,
            result: GameResult::Lost,
            ending: Ending::Checkmate,
            rating: None,
            opponent_rating: None,
            opening: None,
            moves: "e4 b6".into(),
        };
        let drawn = FetchedGame {
            address: "https://lichess.org/c".into(),
            ended_at: at(7000),
            result: GameResult::Drawn,
            ending: Ending::Other,
            opening: Some("Italian Game".into()),
            moves: "e4 e5".into(),
            ..lost.clone()
        };
        let games = [won, lost, drawn];
        for body in [&body, &format!("{body}\n")] {
            for chunk_size in [1, 100, 10_000] {
                assert_eq!(read(body, chunk_size).unwrap(), games, "{chunk_size}");
            }
        }
    }

    #[test]
    fn a_lichess_game_ends_as_its_status_says() {
        // The same whoever won.
        for game in [
            WON,
            &WON.replace(r#""winner":"black""#, r#""winner":"white""#),
        ] {
            for (status, ending) in [
                ("mate", Ending::Checkmate),
                ("resign", Ending::Resignation),
                ("outoftime", Ending::Time),
                ("timeout", Ending::Left),
                ("variantEnd", Ending::Other),
            ] {
                let body = game.replace("resign", status);
                assert_eq!(answer(&body).unwrap().games[0].ending, ending, "{status}");
            }
        }
        // Out of time against an opponent who cannot win.
        let drawn = DRAWN.replace(r#""status":"draw""#, r#""status":"outoftime""#);
        let game = &answer(&drawn).unwrap().games[0];
        assert_eq!(
            (game.result, game.ending),
            (GameResult::Drawn, Ending::Other)
        );
    }

    #[test]
    fn a_rating_on_lichess_is_after_the_game() {
        let own = r#""rating":1833,"ratingDiff":6"#;
        for (rating, expected) in [
            (own, Some(1839)),
            (r#""rating":1833,"ratingDiff":-6"#, Some(1827)),
            (r#""rating":1833"#, None),
        ] {
            let game = answer(&WON.replace(own, rating)).unwrap().games.remove(0);
            assert_eq!((game.rating, game.opponent_rating), (expected, Some(1692)));
        }
    }

    #[test]
    fn a_game_has_its_address() {
        assert_eq!(
            answer(WON).unwrap().games[0].address,
            "https://lichess.org/a1B2c3D4"
        );
        for id in ["", "../login", "a?b", "é"] {
            let body = WON.replace("a1B2c3D4", id);
            assert_eq!(answer(&body), Err(LookupFailure::Site), "{id}");
        }
    }

    #[test]
    fn the_oldest_start_counts_games_that_are_left_out() {
        let start = |body: &str| answer(body).unwrap().oldest_start;
        assert_eq!(start(&[WON, VARIANT, LOST].join("\n")), Some(at(500)));
        assert_eq!(start(&[LOST, WON].join("\n")), Some(at(1000)));
        assert_eq!(start(""), None);
    }

    #[test]
    fn unfinished_and_unreadable_games_and_variants_are_left_out() {
        let body = [UNFINISHED, VARIANT, "nonsense", WON].join("\n");
        assert_eq!(read(&body, 100).unwrap().len(), 1);
    }

    #[test]
    fn no_games_is_not_the_same_as_an_answer_that_cannot_be_read() {
        assert_eq!(read("", 1), Err(LookupFailure::NoGames));
        assert_eq!(read(UNFINISHED, 100), Err(LookupFailure::NoGames));
        assert_eq!(read("<html>", 100), Err(LookupFailure::Site));
    }

    #[test]
    fn an_answer_that_never_ends_is_given_up() {
        let mut reader = GameReader::new(&account("someone"));
        let chunk = vec![b'a'; SIZE_LIMIT / 2];
        assert_eq!(reader.push(&chunk), Ok(()));
        assert_eq!(reader.push(&chunk), Ok(()));
        assert_eq!(reader.push(b"a"), Err(LookupFailure::Site));
    }

    #[test]
    fn the_address_asks_for_the_right_games() {
        let games = "https://lichess.org/api/games/user/someone?max=200&rated=true&perfType=blitz,rapid&opening=true";
        assert_eq!(address(&account("someone"), &your_games_ask()), games);
    }

    #[test]
    fn the_address_names_the_speeds_and_the_period() {
        let ask = LichessAsk {
            speeds: vec![Speed::Bullet, Speed::Daily],
            since: Some(at(1000)),
            until: Some(at(2000)),
            most_games: 22,
        };
        assert_eq!(
            address(&account("someone"), &ask),
            "https://lichess.org/api/games/user/someone?max=22&rated=true&perfType=ultraBullet,bullet,correspondence&opening=true&since=1000&until=2000"
        );
    }

    #[test]
    fn a_game_has_the_speed_lichess_gives_it() {
        let of = |speed: &str| answer(&LOST.replace("blitz", speed)).unwrap();
        for (name, speed) in [
            ("ultraBullet", Speed::Bullet),
            ("bullet", Speed::Bullet),
            ("blitz", Speed::Blitz),
            ("rapid", Speed::Rapid),
            ("classical", Speed::Classical),
            ("correspondence", Speed::Daily),
        ] {
            assert_eq!(of(name).games[0].speed, speed, "{name}");
        }
        let unknown = of("hyper");
        assert_eq!((unknown.games, unknown.lines), (vec![], 1));
    }

    #[test]
    fn an_answer_without_games_is_no_failure() {
        for (body, lines) in [("", 0), (UNFINISHED, 1)] {
            let answer = answer(body).unwrap();
            assert_eq!((answer.games, answer.lines), (vec![], lines), "{body}");
        }
    }

    /// Counts with answers from `answer`, and returns the failures with the
    /// names that were asked for and saved.
    fn count(
        sites: &Sites,
        answer: impl Fn(&str) -> Result<Vec<FetchedGame>, LookupFailure>,
    ) -> (Vec<Option<LookupFailure>>, Vec<String>, Vec<String>) {
        let asked = RefCell::new(vec![]);
        let saved = RefCell::new(vec![]);
        let accounts = ["one", "two", "three"].map(account).to_vec();
        let fetch = async |account: Account| {
            asked.borrow_mut().push(account.username().to_owned());
            answer(account.username())
        };
        let save = |account: &Account, _: &[FetchedGame]| {
            saved.borrow_mut().push(account.username().to_owned());
            Ok(())
        };
        let counting = count_all(accounts, sites, Instant::now, pending(), fetch, save);
        let lookups = tauri::async_runtime::block_on(counting).unwrap();
        let failures = lookups.iter().map(|lookup| lookup.failure).collect();
        (failures, asked.into_inner(), saved.into_inner())
    }

    #[test]
    fn a_failed_account_does_not_hide_the_others() {
        let (failures, _, saved) = count(&Sites::default(), |name| match name {
            "two" => Err(LookupFailure::UnknownAccount),
            _ => Ok(vec![]),
        });
        assert_eq!(failures, [None, Some(LookupFailure::UnknownAccount), None]);
        assert_eq!(saved, ["one", "three"]);
    }

    #[test]
    fn lichess_is_left_alone_after_a_refusal() {
        let sites = Sites::default();
        let refused = Some(LookupFailure::TooManyRequests);
        let (failures, asked, saved) = count(&sites, |name| match name {
            "one" => Ok(vec![]),
            _ => Err(LookupFailure::TooManyRequests),
        });
        assert_eq!(failures, [None, refused, refused]);
        assert_eq!(asked, ["one", "two"]);
        assert_eq!(saved, ["one"]);

        let (failures, asked, _) = count(&sites, |_| Ok(vec![]));
        assert_eq!(failures, [refused; 3], "also in a new search");
        assert!(asked.is_empty());
    }

    #[test]
    fn a_refusal_by_one_site_does_not_stop_the_other() {
        let accounts = [Site::Lichess, Site::ChessCom, Site::Lichess, Site::ChessCom]
            .map(|site| Account::new(site, "someone").unwrap());
        let fetch = async |account: Account| match account.site() {
            Site::Lichess => Err(LookupFailure::TooManyRequests),
            Site::ChessCom => Ok(vec![]),
        };
        let sites = Sites::default();
        let counting = count_all(
            accounts.to_vec(),
            &sites,
            Instant::now,
            pending(),
            fetch,
            |_, _| Ok(()),
        );
        let lookups = tauri::async_runtime::block_on(counting).unwrap();
        let failures: Vec<_> = lookups.iter().map(|lookup| lookup.failure).collect();
        let refused = Some(LookupFailure::TooManyRequests);
        assert_eq!(failures, [refused, None, refused, None]);
    }

    #[test]
    fn a_cancelled_search_keeps_the_accounts_that_were_done() {
        let search = GameSearch::default();
        let running = search.start().unwrap();
        let sites = Sites::default();
        let saved = Cell::new(0);
        let fetch = async |account: Account| {
            if account.username() == "two" {
                search.cancel();
                pending::<()>().await;
            }
            Ok(vec![])
        };
        let counting = count_all(
            ["one", "two", "three"].map(account).to_vec(),
            &sites,
            Instant::now,
            running.cancel.notified(),
            fetch,
            |_, _| {
                saved.set(saved.get() + 1);
                Ok(())
            },
        );
        let lookups = tauri::async_runtime::block_on(counting).unwrap();
        assert_eq!((lookups.len(), saved.get()), (1, 1));
    }

    #[test]
    fn only_one_search_runs_at_a_time() {
        let search = GameSearch::default();
        search.cancel();
        let running = search.start();
        assert!(running.is_some());
        assert!(search.start().is_none());
        drop(running);
        assert!(search.start().is_some());
    }

    #[test]
    fn a_search_waits_while_something_else_asks_lichess() {
        tauri::async_runtime::block_on(async {
            let sites = Sites::default();
            let first = sites
                .to(Site::Lichess)
                .ask(Instant::now, pending::<Result<(), _>>());
            let mut first = Box::pin(first);
            select! {
                biased;
                _ = &mut first => {}
                () = ready(()) => {}
            }
            let asked = Cell::new(false);
            let fetch = async |_| {
                asked.set(true);
                Ok(vec![])
            };
            let accounts = vec![account("one")];
            let counting = count_all(accounts, &sites, Instant::now, pending(), fetch, |_, _| {
                Ok(())
            });
            pin!(counting);
            select! {
                biased;
                _ = &mut counting => panic!("did not wait"),
                () = ready(()) => {}
            }
            assert!(!asked.get());
            drop(first);
            assert_eq!(counting.await.unwrap().len(), 1);
        });
    }

    /// Run it by hand: `cargo test -p chess-trainer -- --ignored`. The name
    /// belongs to the founder of Lichess.
    #[test]
    #[ignore = "asks Lichess on the network"]
    fn lichess_gives_games() {
        tauri::async_runtime::block_on(async {
            let client = client_builder("test").build().unwrap();
            let channel = Channel::new(|_| Ok(()));
            let games = fetch(&client, account("thibault"), &channel).await.unwrap();
            assert!(games.len() > 100, "{}", games.len());
            assert!(games.iter().any(|game| game.opening.is_some()));
            let unknown = fetch(&client, account("zzqqxxnotauser99"), &channel).await;
            assert_eq!(unknown, Err(LookupFailure::UnknownAccount));
        });
    }

    #[test]
    #[ignore = "asks Lichess on the network"]
    fn lichess_gives_bullet_games_of_a_past_period() {
        tauri::async_runtime::block_on(async {
            let client = client_builder("test").build().unwrap();
            let at = |time: &str| time.parse::<Timestamp>().unwrap();
            let (since, until) = (at("2023-01-01T00:00:00Z"), at("2023-12-31T23:59:59Z"));
            let ask = LichessAsk {
                speeds: vec![Speed::Bullet],
                since: Some(since),
                until: Some(until),
                most_games: 20,
            };
            let thibault = account("thibault");
            let answer = fetch_from_lichess(&client, &thibault, &ask, |_| {});
            let games = answer.await.unwrap().games;
            assert!(!games.is_empty());
            for game in games {
                assert_eq!(game.speed, Speed::Bullet);
                // Lichess goes by the start, so a game can end a little after.
                let ended_at = game.ended_at;
                let last = at("2024-01-01T01:00:00Z");
                assert!(since <= ended_at && ended_at < last, "{ended_at}");
            }
        });
    }
}
