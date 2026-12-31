//! Fetches the games of the player's Accounts. The Trainer decides what to ask for,
//! and keeps them.

use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::{Duration, Instant},
};

use jiff::Timestamp;
use reqwest::{Client, header::ACCEPT};
use serde::{Deserialize, Deserializer, Serialize, de::Error};
use tauri::{AppHandle, State, ipc::Channel};
use tokio::{pin, select, sync::Notify};
use trainer::{
    Account, Answer, Ask, Dashboard, Ending, FetchKind, FetchedGame, FocusChoices, FocusItem,
    GameResult, LichessAsk, PlannedDay, Side, Site, Speed, Trainer, YourGames,
};

use crate::{
    Failure, SharedTrainer,
    accounts::{self, LookupFailure, client_builder},
    chess_com::{self, MonthAnswer},
    logged_failure,
    sites::Sites,
    with_trainer,
};

/// How long a site may be silent. All the games may take longer.
const SILENCE_LIMIT: Duration = Duration::from_secs(30);

/// Far more than a page of games takes, which is about 1 kB each. Turning Points
/// can ask for more games than that, see `Trainer::lichess_ask`.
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
    /// About how many it stops after. `None` for a check, which takes all that
    /// are new.
    most_games: Option<usize>,
}

/// How it went for one Account.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameLookup {
    pub account: Account,
    pub failure: Option<LookupFailure>,
}

/// Why the games of an Account were not fetched.
#[derive(Debug)]
pub enum Failed {
    /// Only this Account is left out.
    Site(LookupFailure),
    /// Everything ends.
    Trainer(Failure),
}

impl From<LookupFailure> for Failed {
    fn from(failure: LookupFailure) -> Self {
        Self::Site(failure)
    }
}

impl From<Failure> for Failed {
    fn from(failure: Failure) -> Self {
        Self::Trainer(failure)
    }
}

/// Asks a site when it is its turn. To the site, a failure of the Trainer is no
/// failure.
pub async fn ask_in_turn<T>(
    sites: &Sites,
    site: Site,
    request: impl Future<Output = Result<T, Failed>>,
) -> Result<T, Failed> {
    let request = async {
        match request.await {
            Ok(answer) => Ok(Ok(answer)),
            Err(Failed::Trainer(failure)) => Ok(Err(failure)),
            Err(Failed::Site(failure)) => Err(failure),
        }
    };
    Ok(sites.to(site).ask(Instant::now, request).await??)
}

/// Looks for new games: `by_itself` of the ticked Accounts that were not tried
/// today, otherwise of those in the Selection. Accounts that were not reached
/// before the player cancelled are left out.
#[tauri::command]
pub async fn check_games(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    sites: State<'_, Sites>,
    search: State<'_, GameSearch>,
    by_itself: bool,
    on_progress: Channel<Progress>,
) -> Result<Vec<GameLookup>, Failure> {
    let Some((running, accounts)) = begin_check(&search, &trainer, by_itself)? else {
        return Ok(vec![]);
    };
    let kind = FetchKind::Check;
    fetch_accounts(
        &app,
        &trainer,
        &sites,
        &running,
        accounts,
        kind,
        on_progress,
    )
    .await
}

/// The Accounts to check. `None` if a check by itself must give way to the search
/// that is running.
fn begin_check<'a>(
    search: &'a GameSearch,
    trainer: &Mutex<Result<Trainer, Failure>>,
    by_itself: bool,
) -> Result<Option<(Running<'a>, Vec<Account>)>, Failure> {
    let running = match search.start() {
        None if by_itself => return Ok(None),
        running => running.ok_or_else(is_searching)?,
    };
    let accounts = with_trainer(trainer, |trainer| {
        if by_itself {
            trainer.accounts_to_check()
        } else {
            Ok(trainer.selection()?.accounts)
        }
    })?;
    Ok(Some((running, accounts)))
}

fn is_searching() -> Failure {
    logged_failure("games are being fetched already")
}

/// Fetches the games of an Account from before those that are kept.
#[tauri::command]
pub async fn fetch_older_games(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    sites: State<'_, Sites>,
    search: State<'_, GameSearch>,
    account: Account,
    on_progress: Channel<Progress>,
) -> Result<Vec<GameLookup>, Failure> {
    let kind = FetchKind::Older;
    fetch_one(&app, &trainer, &sites, &search, account, kind, on_progress).await
}

/// Looks for new games of one Account, ticked in the Selection or not.
#[tauri::command]
pub async fn check_account(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    sites: State<'_, Sites>,
    search: State<'_, GameSearch>,
    account: Account,
    on_progress: Channel<Progress>,
) -> Result<Vec<GameLookup>, Failure> {
    let kind = FetchKind::Check;
    fetch_one(&app, &trainer, &sites, &search, account, kind, on_progress).await
}

async fn fetch_one(
    app: &AppHandle,
    trainer: &Mutex<Result<Trainer, Failure>>,
    sites: &Sites,
    search: &GameSearch,
    account: Account,
    kind: FetchKind,
    on_progress: Channel<Progress>,
) -> Result<Vec<GameLookup>, Failure> {
    let running = search.start().ok_or_else(is_searching)?;
    let accounts = vec![account];
    fetch_accounts(app, trainer, sites, &running, accounts, kind, on_progress).await
}

/// Stops the search in progress, if there is one. What is complete is kept.
#[tauri::command]
pub fn cancel_fetching(search: State<GameSearch>) {
    search.cancel();
}

async fn fetch_accounts(
    app: &AppHandle,
    trainer: &Mutex<Result<Trainer, Failure>>,
    sites: &Sites,
    running: &Running<'_>,
    accounts: Vec<Account>,
    kind: FetchKind,
    on_progress: Channel<Progress>,
) -> Result<Vec<GameLookup>, Failure> {
    let client = &client(app)?;
    let on_progress = &on_progress;
    let fetch = |account: Account| async move {
        let report = |games, most_games| {
            // The search goes on even if its progress cannot be shown.
            let _ = on_progress.send(Progress {
                account: account.clone(),
                games,
                most_games,
            });
        };
        fetch_games(client, trainer, &account, kind, report).await
    };
    fetch_all(accounts, sites, running.cancel.notified(), fetch).await
}

/// One Account at a time. Those that were not reached before `cancelled` are
/// left out.
async fn fetch_all<F: Future<Output = Result<bool, Failed>>>(
    accounts: Vec<Account>,
    sites: &Sites,
    cancelled: impl Future<Output = ()>,
    fetch: impl Fn(Account) -> F,
) -> Result<Vec<GameLookup>, Failure> {
    pin!(cancelled);
    let mut lookups = vec![];
    for account in accounts {
        let fetched = select! {
            biased;
            () = &mut cancelled => break,
            fetched = ask_in_turn(sites, account.site(), fetch(account.clone())) => fetched,
        };
        let failure = match fetched {
            Ok(_) => None,
            Err(Failed::Site(failure)) => Some(failure),
            Err(Failed::Trainer(failure)) => return Err(failure),
        };
        lookups.push(GameLookup { account, failure });
    }
    Ok(lookups)
}

/// Carries out one fetch, inside `ask_in_turn`. `report` is told how many games
/// there are, and about how many it stops after. `false` if the Trainer says that
/// there is nothing to do now, such as when it is too early.
pub async fn fetch_games(
    client: &Client,
    trainer: &Mutex<Result<Trainer, Failure>>,
    account: &Account,
    kind: FetchKind,
    report: impl Fn(usize, Option<usize>),
) -> Result<bool, Failed> {
    let report = &report;
    let get = async |ask, games, most_games| {
        let report = |more| report(games + more, most_games);
        ask_site(client, account, ask, report).await
    };
    carry_out(trainer, account, kind, get, report).await
}

/// `get` is told what to ask, how many games there are before the answer, and
/// about how many it stops after.
async fn carry_out<F: Future<Output = Result<Answer, LookupFailure>>>(
    trainer: &Mutex<Result<Trainer, Failure>>,
    account: &Account,
    kind: FetchKind,
    get: impl Fn(Ask, usize, Option<usize>) -> F,
    report: impl Fn(usize, Option<usize>),
) -> Result<bool, Failed> {
    let started = with_trainer(trainer, |trainer| trainer.start_game_fetch(account, kind))?;
    let Some(mut fetching) = started else {
        return Ok(false);
    };
    let most_games = fetching.most_games();
    report(0, most_games);
    while let Some(ask) = fetching.next().cloned() {
        let answer = get(ask, fetching.games(), most_games).await?;
        with_trainer(trainer, |trainer| {
            trainer.take_answer(&mut fetching, answer)
        })?;
        report(fetching.games(), most_games);
    }
    Ok(true)
}

/// `report` is told how many games of the answer have arrived.
async fn ask_site(
    client: &Client,
    account: &Account,
    ask: Ask,
    report: impl Fn(usize),
) -> Result<Answer, LookupFailure> {
    Ok(match ask {
        Ask::Joined => Answer::Joined(accounts::lichess_joined(client, account).await?),
        Ask::Lichess(ask) => {
            let LichessAnswer {
                games,
                lines,
                oldest_start,
            } = fetch_from_lichess(client, account, &ask, report).await?;
            Answer::Lichess {
                games,
                lines,
                oldest_start,
            }
        }
        Ask::Months => Answer::Months(chess_com::months(client, account).await?),
        Ask::Month { month, etag } => {
            match chess_com::month(client, account, &month, etag.as_deref()).await? {
                MonthAnswer::Games { games, etag } => Answer::Month { games, etag },
                MonthAnswer::Unchanged => Answer::Unchanged,
            }
        }
    })
}

#[tauri::command]
pub fn your_games(trainer: SharedTrainer) -> Result<YourGames, Failure> {
    with_trainer(&trainer, |trainer| trainer.your_games())
}

/// Off the main thread, since it takes a moment.
#[tauri::command(async)]
pub fn dashboard(trainer: SharedTrainer) -> Result<Dashboard, Failure> {
    with_trainer(&trainer, |trainer| trainer.dashboard())
}

/// What the player chose to see on the dashboard.
#[tauri::command]
pub fn set_shown(
    trainer: SharedTrainer,
    account: Account,
    speed: Option<Speed>,
) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_shown(&account, speed))
}

#[tauri::command]
pub fn focus(trainer: SharedTrainer) -> Result<FocusChoices, Failure> {
    with_trainer(&trainer, |trainer| trainer.focus())
}

/// `false`, and nothing is changed, when three others are chosen.
#[tauri::command]
pub fn choose_focus(trainer: SharedTrainer, item: FocusItem) -> Result<bool, Failure> {
    with_trainer(&trainer, |trainer| trainer.choose_focus(&item))
}

#[tauri::command]
pub fn turn_down(trainer: SharedTrainer, item: FocusItem) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.turn_down(&item))
}

/// Neither chosen nor turned down.
#[tauri::command]
pub fn forget_focus(trainer: SharedTrainer, item: FocusItem) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.forget_focus(&item))
}

/// Replaces the whole plan. No days is no plan.
#[tauri::command]
pub fn set_planned_days(trainer: SharedTrainer, days: Vec<PlannedDay>) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_planned_days(&days))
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

pub fn no_connection(error: reqwest::Error) -> LookupFailure {
    eprintln!("could not fetch games: {error}");
    LookupFailure::NoConnection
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
pub mod tests {
    use std::{
        cell::{Cell, RefCell},
        future::{pending, ready},
    };

    use serde_json::json;
    use tauri::async_runtime::block_on;
    use trainer::{
        Environment, Focus, Gain, GamesNeeded, InFocus, Motif, Progressed, Reason, Recommended,
        TrainNext, TrainedIn,
    };

    use super::*;

    /// Shortened answers from Lichess, as they were in December 2026.
    const WON: &str = r#"{"id":"a1B2c3D4","rated":true,"createdAt":1000,"lastMoveAt":5000,"variant":"standard","speed":"rapid","status":"resign","players":{"white":{"user":{"name":"Other","id":"other"},"rating":1698,"ratingDiff":-6},"black":{"user":{"name":"Some_One","id":"some_one"},"rating":1833,"ratingDiff":6}},"winner":"black","opening":{"eco":"B30","name":"Sicilian Defense: Old Sicilian","ply":4},"moves":"e4 c5 Nf3 Nc6"}"#;
    const LOST: &str = r#"{"id":"b","createdAt":2000,"lastMoveAt":6000,"variant":"standard","speed":"blitz","status":"mate","players":{"white":{"user":{"id":"some_one"}},"black":{"user":{"id":"other"}}},"winner":"black","moves":"e4 b6"}"#;
    const DRAWN: &str = r#"{"id":"c","createdAt":3000,"lastMoveAt":7000,"variant":"standard","speed":"blitz","status":"draw","players":{"white":{"user":{"id":"some_one"}},"black":{}},"opening":{"eco":"C50","name":"Italian Game"},"moves":"e4 e5"}"#;
    const UNFINISHED: &str = r#"{"id":"d","createdAt":4000,"variant":"standard","speed":"blitz","status":"aborted","players":{"white":{"user":{"id":"some_one"}},"black":{"user":{"id":"other"}}},"moves":"e4 e5"}"#;
    const VARIANT: &str = r#"{"id":"e","createdAt":500,"lastMoveAt":900,"variant":"chess960","speed":"blitz","status":"mate","players":{"white":{"user":{"id":"some_one"}},"black":{"user":{"id":"other"}}},"winner":"white","moves":"e4 e5"}"#;

    /// A Trainer in memory at the end of 2026, with one Account, which is ticked.
    pub fn with_account(site: Site) -> (Mutex<Result<Trainer, Failure>>, Account) {
        let now: jiff::Zoned = "2026-12-28T12:00:00[UTC]".parse().unwrap();
        let mut trainer = Trainer::open(Environment {
            clock: Box::new(move || now.clone()),
            seed: 1,
            database: ":memory:".into(),
        })
        .unwrap();
        let account = Account::new(site, "someone").unwrap();
        trainer.add_account(&account).unwrap();
        (Mutex::new(Ok(trainer)), account)
    }

    fn account(username: &str) -> Account {
        Account::new(Site::Lichess, username).unwrap()
    }

    fn read(body: &str, chunk_size: usize) -> Result<Vec<FetchedGame>, LookupFailure> {
        let mut reader = GameReader::new(&account("Some_One"));
        for chunk in body.as_bytes().chunks(chunk_size) {
            reader.push(chunk)?;
        }
        Ok(reader.finish()?.games)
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
    fn a_game_ended_with_its_last_move() {
        let dated = WON.replace("5000", "1767351600123");
        let games = read(&dated, 100).unwrap();
        assert_eq!(games[0].ended_at, at(1_767_351_600_123));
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
    fn an_answer_that_cannot_be_read_is_a_failure() {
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

    /// Fetches with answers from `answer`, and returns the failures with the names
    /// that were asked for.
    fn fetch(
        sites: &Sites,
        answer: impl Fn(&str) -> Result<bool, Failed>,
    ) -> (Vec<Option<LookupFailure>>, Vec<String>) {
        let asked = RefCell::new(vec![]);
        let accounts = ["one", "two", "three"].map(account).to_vec();
        let fetch = async |account: Account| {
            asked.borrow_mut().push(account.username().to_owned());
            answer(account.username())
        };
        let lookups = block_on(fetch_all(accounts, sites, pending(), fetch)).unwrap();
        let failures = lookups.iter().map(|lookup| lookup.failure).collect();
        (failures, asked.into_inner())
    }

    #[test]
    fn a_failed_account_does_not_hide_the_others() {
        let (failures, asked) = fetch(&Sites::default(), |name| match name {
            "two" => Err(LookupFailure::UnknownAccount.into()),
            _ => Ok(true),
        });
        assert_eq!(failures, [None, Some(LookupFailure::UnknownAccount), None]);
        assert_eq!(asked, ["one", "two", "three"]);
    }

    #[test]
    fn lichess_is_left_alone_after_a_refusal() {
        let sites = Sites::default();
        let refused = Some(LookupFailure::TooManyRequests);
        let (failures, asked) = fetch(&sites, |name| match name {
            "one" => Ok(true),
            _ => Err(LookupFailure::TooManyRequests.into()),
        });
        assert_eq!(failures, [None, refused, refused]);
        assert_eq!(asked, ["one", "two"]);

        let (failures, asked) = fetch(&sites, |_| Ok(true));
        assert_eq!(failures, [refused; 3], "also in a new search");
        assert!(asked.is_empty());
    }

    #[test]
    fn a_refusal_by_one_site_does_not_stop_the_other() {
        let accounts = [Site::Lichess, Site::ChessCom, Site::Lichess, Site::ChessCom]
            .map(|site| Account::new(site, "someone").unwrap());
        let fetch = async |account: Account| match account.site() {
            Site::Lichess => Err(LookupFailure::TooManyRequests.into()),
            Site::ChessCom => Ok(true),
        };
        let sites = Sites::default();
        let fetching = fetch_all(accounts.to_vec(), &sites, pending(), fetch);
        let lookups = block_on(fetching).unwrap();
        let failures: Vec<_> = lookups.iter().map(|lookup| lookup.failure).collect();
        let refused = Some(LookupFailure::TooManyRequests);
        assert_eq!(failures, [refused, None, refused, None]);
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
                Ok(true)
            };
            let accounts = vec![account("one")];
            let fetching = fetch_all(accounts, &sites, pending(), fetch);
            pin!(fetching);
            select! {
                biased;
                _ = &mut fetching => panic!("did not wait"),
                () = ready(()) => {}
            }
            assert!(!asked.get());
            drop(first);
            assert_eq!(fetching.await.unwrap().len(), 1);
        });
    }

    fn blitz(ended_at: &str) -> FetchedGame {
        FetchedGame {
            address: format!("https://example.test/{ended_at}"),
            ended_at: ended_at.parse().unwrap(),
            ..answer(LOST).unwrap().games.remove(0)
        }
    }

    /// How many games are kept for the Accounts of the Selection.
    fn kept(trainer: &Mutex<Result<Trainer, Failure>>) -> usize {
        with_trainer(trainer, |trainer| {
            let selection = trainer.selection()?;
            let mut kept = 0;
            for account in &selection.accounts {
                kept += trainer.kept_to_go_through(account, &selection)?.len();
            }
            Ok(kept)
        })
        .unwrap()
    }

    #[test]
    fn a_fetch_asks_until_the_trainer_is_done() {
        let (trainer, account) = with_account(Site::Lichess);
        let (asked, reported) = (Cell::new(0), RefCell::new(vec![]));
        let get = |ask: Ask, _, _| {
            asked.set(asked.get() + 1);
            ready(Ok(match (asked.get(), ask) {
                (1, Ask::Joined) => Answer::Joined(None),
                (2, Ask::Lichess(_)) => Answer::Lichess {
                    games: vec![blitz("2026-12-27T12:00:00Z")],
                    lines: 250,
                    oldest_start: Some("2026-12-27T11:00:00Z".parse().unwrap()),
                },
                (3, Ask::Lichess(_)) => Answer::Lichess {
                    games: vec![blitz("2026-12-26T12:00:00Z")],
                    lines: 1,
                    oldest_start: None,
                },
                (_, ask) => panic!("not to be asked now: {ask:?}"),
            }))
        };
        let report = |games, most_games| reported.borrow_mut().push((games, most_games));
        let fetch = || block_on(carry_out(&trainer, &account, FetchKind::Check, get, report));
        assert!(fetch().unwrap());
        assert_eq!((asked.get(), kept(&trainer)), (3, 2));
        let most = Some(1000);
        assert_eq!(
            *reported.borrow(),
            [(0, most), (0, most), (1, most), (2, most)]
        );

        assert!(!fetch().unwrap(), "too early");
        assert_eq!((asked.get(), reported.borrow().len()), (3, 4));
    }

    #[test]
    fn a_refusal_keeps_what_was_done_and_stops_the_site() {
        let (trainer, someone) = with_account(Site::ChessCom);
        let other = Account::new(Site::ChessCom, "other").unwrap();
        let on_lichess = account("someone");
        with_trainer(&trainer, |trainer| {
            trainer.add_account(&other)?;
            trainer.add_account(&on_lichess)
        })
        .unwrap();
        let asked = RefCell::new(vec![]);
        let get = |ask: Ask, _, _| {
            let answer = match &ask {
                Ask::Months => Ok(Answer::Months(vec!["2026-12".into(), "2026-11".into()])),
                Ask::Month { month, .. } if month == "2026-12" => Ok(Answer::Month {
                    games: vec![blitz("2026-12-27T12:00:00Z")],
                    etag: None,
                }),
                Ask::Month { .. } => Err(LookupFailure::TooManyRequests),
                Ask::Joined => Err(LookupFailure::NoConnection),
                Ask::Lichess(_) => panic!("Joined failed"),
            };
            asked.borrow_mut().push(ask);
            ready(answer)
        };
        let sites = Sites::default();
        let accounts = vec![someone, other, on_lichess];
        let trainer = &trainer;
        let fetching = fetch_all(accounts, &sites, pending(), |account| async move {
            carry_out(trainer, &account, FetchKind::Check, get, |_, _| {}).await
        });
        let lookups = block_on(fetching).unwrap();
        let failures: Vec<_> = lookups.iter().map(|lookup| lookup.failure).collect();
        let refused = Some(LookupFailure::TooManyRequests);
        assert_eq!(
            failures,
            [refused, refused, Some(LookupFailure::NoConnection)]
        );
        assert_eq!(asked.borrow().len(), 4, "nothing for the second Account");
        assert_eq!(kept(trainer), 1);
    }

    #[test]
    fn a_cancelled_fetch_keeps_the_accounts_that_were_done() {
        let (trainer, someone) = with_account(Site::Lichess);
        let other = account("other");
        with_trainer(&trainer, |trainer| trainer.add_account(&other)).unwrap();
        let search = GameSearch::default();
        let running = search.start().unwrap();
        let (trainer, search) = (&trainer, &search);
        let fetch = |account: Account| async move {
            let get = async |ask: Ask, _, _| {
                if account.username() == "other" {
                    search.cancel();
                    pending::<()>().await;
                }
                Ok(match ask {
                    Ask::Joined => Answer::Joined(None),
                    _ => Answer::Lichess {
                        games: vec![blitz("2026-12-27T12:00:00Z")],
                        lines: 1,
                        oldest_start: None,
                    },
                })
            };
            carry_out(trainer, &account, FetchKind::Check, get, |_, _| {}).await
        };
        let sites = Sites::default();
        let accounts = vec![someone.clone(), other];
        let fetching = fetch_all(accounts, &sites, running.cancel.notified(), fetch);
        let lookups = block_on(fetching).unwrap();
        let done = GameLookup {
            account: someone,
            failure: None,
        };
        assert_eq!((lookups, kept(trainer)), (vec![done], 1));
    }

    #[test]
    fn a_check_by_itself_does_nothing_while_a_search_runs() {
        let (trainer, someone) = with_account(Site::Lichess);
        let other = account("other");
        with_trainer(&trainer, |trainer| trainer.add_account(&other)).unwrap();
        let search = GameSearch::default();
        let accounts = |by_itself| {
            let begun = begin_check(&search, &trainer, by_itself).unwrap();
            begun.map(|(_running, accounts)| accounts)
        };
        assert_eq!(accounts(true), Some(vec![someone.clone()]), "the ticked");
        assert_eq!(accounts(false), Some(vec![someone, other]), "the Selection");
        let _running = search.start().unwrap();
        assert_eq!(accounts(true), None);
        assert!(begin_check(&search, &trainer, false).is_err());
    }

    #[test]
    fn a_failure_of_the_trainer_is_not_one_of_the_site() {
        let trainer = Mutex::new(Err(Failure::Progress));
        let sites = Sites::default();
        let get = |_, _, _| ready(Err(LookupFailure::TooManyRequests));
        let trainer = &trainer;
        let fetching = fetch_all(
            vec![account("one")],
            &sites,
            pending(),
            |account| async move {
                carry_out(trainer, &account, FetchKind::Check, get, |_, _| {}).await
            },
        );
        assert!(matches!(block_on(fetching), Err(Failure::Progress)));
        let next = sites.to(Site::Lichess).ask(Instant::now, ready(Ok(())));
        assert_eq!(block_on(next), Ok(()), "the site is not left alone");
    }

    #[test]
    fn the_ui_gets_how_far_a_fetch_is() {
        let progress = |most_games| {
            serde_json::to_string(&Progress {
                account: account("someone"),
                games: 7,
                most_games,
            })
            .unwrap()
        };
        assert_eq!(
            progress(Some(1000)),
            r#"{"account":{"site":"lichess","username":"someone"},"games":7,"mostGames":1000}"#
        );
        assert!(progress(None).ends_with(r#""mostGames":null}"#));
    }

    #[test]
    fn the_ui_gets_the_dashboard_as_it_expects() {
        let (trainer, _) = with_account(Site::Lichess);
        let mut dashboard: Dashboard =
            with_trainer(&trainer, |trainer| trainer.dashboard()).unwrap();
        let shown = dashboard.shown.as_mut().unwrap();
        shown.answer = Some(Progressed::TooEarly { games: 6, of: 30 });
        let json = serde_json::to_value(&dashboard).unwrap();
        assert_eq!(json["beganOn"], "2026-12-28");
        assert_eq!(json["shown"]["speeds"], serde_json::json!([]));
        assert_eq!(
            json["shown"]["answer"],
            serde_json::json!({"kind": "tooEarly", "games": 6, "of": 30})
        );
    }

    #[test]
    fn the_ui_gets_the_plan_as_it_expects() {
        let (trainer, _) = with_account(Site::Lichess);
        let json = json!([{"weekday": 1, "time": "18:30"}, {"weekday": 3, "time": null}]);
        let days: Vec<PlannedDay> = serde_json::from_value(json.clone()).unwrap();
        with_trainer(&trainer, |trainer| trainer.set_planned_days(&days)).unwrap();
        let dashboard = with_trainer(&trainer, |trainer| trainer.dashboard()).unwrap();
        assert_eq!(
            serde_json::to_value(dashboard).unwrap()["plannedDays"],
            json
        );
    }

    #[test]
    fn the_ui_gets_the_focus_as_it_expects() {
        let opening = || TrainedIn::Opening {
            id: "kings-gambit".into(),
            name: "King's Gambit".into(),
            side: Side::White,
        };
        let motif = || TrainedIn::Motif {
            motif: Motif::YourGames,
        };
        let opening_json = json!({
            "kind": "opening", "id": "kings-gambit", "name": "King's Gambit", "side": "white"
        });
        let motif_json = json!({"kind": "motif", "motif": "your-games"});

        let next = [
            (
                TrainNext::Learn {
                    line_id: "a".into(),
                },
                json!({"kind": "learn", "lineId": "a"}),
            ),
            (TrainNext::Practice, json!({"kind": "practice"})),
            (
                TrainNext::Exercises { is_started: true },
                json!({"kind": "exercises", "isStarted": true}),
            ),
            (
                TrainNext::Returns { in_days: 2 },
                json!({"kind": "returns", "inDays": 2}),
            ),
            (TrainNext::NoExercises, json!({"kind": "noExercises"})),
        ];
        let reasons = [
            (
                Reason::LeftTheLines {
                    left: 2,
                    games: 5,
                    since_began: true,
                },
                json!({"kind": "leftTheLines", "left": 2, "games": 5, "sinceBegan": true}),
            ),
            (
                Reason::ComesBack {
                    gain: Gain::MateInOne,
                    missed: false,
                    games: 3,
                    of_games: 20,
                },
                json!({
                    "kind": "comesBack", "gain": "mate-in-one", "missed": false,
                    "games": 3, "ofGames": 20
                }),
            ),
            (
                Reason::RightFirstTime { right: 12, of: 20 },
                json!({"kind": "rightFirstTime", "right": 12, "of": 20}),
            ),
            (Reason::Course, json!({"kind": "course"})),
            (Reason::NextOpening, json!({"kind": "nextOpening"})),
        ];
        for (what, what_json) in [(opening(), opening_json), (motif(), motif_json)] {
            for (next, next_json) in &next {
                let in_focus = InFocus {
                    what: what.clone(),
                    done: 1,
                    of: 4,
                    next: next.clone(),
                    reason: Some(Reason::Course),
                };
                assert_eq!(
                    serde_json::to_value(in_focus).unwrap(),
                    json!({
                        "what": what_json, "done": 1, "of": 4, "next": next_json,
                        "reason": {"kind": "course"}
                    })
                );
            }
            for (reason, reason_json) in &reasons {
                let recommended = Recommended {
                    what: what.clone(),
                    next: TrainNext::Practice,
                    reason: reason.clone(),
                };
                assert_eq!(
                    serde_json::to_value(recommended).unwrap(),
                    json!({"what": what_json, "next": {"kind": "practice"}, "reason": reason_json})
                );
            }
        }

        let focus = Focus {
            chosen: vec![],
            recommended: vec![],
            games_needed: Some(GamesNeeded { have: 6, need: 20 }),
        };
        assert_eq!(
            serde_json::to_value(focus).unwrap(),
            json!({"chosen": [], "recommended": [], "gamesNeeded": {"have": 6, "need": 20}})
        );
        let choices = FocusChoices {
            chosen: vec![opening()],
            turned_down: vec![],
        };
        assert_eq!(
            serde_json::to_value(choices).unwrap(),
            json!({"chosen": [opening().clone()], "turnedDown": []})
        );

        let item = |json| serde_json::from_str::<FocusItem>(json).unwrap();
        assert_eq!(
            item(r#"{"kind":"opening","id":"kings-gambit"}"#),
            FocusItem::Opening {
                id: "kings-gambit".into()
            }
        );
        assert_eq!(
            item(r#"{"kind":"motif","motif":"your-games"}"#),
            FocusItem::Motif {
                motif: Motif::YourGames
            }
        );
    }

    /// Run it by hand: `cargo test -p chess-trainer -- --ignored`. The name
    /// belongs to the founder of Lichess.
    #[test]
    #[ignore = "asks Lichess on the network"]
    fn lichess_gives_games() {
        tauri::async_runtime::block_on(async {
            let client = client_builder("test").build().unwrap();
            let ask = LichessAsk {
                speeds: Speed::ALL.to_vec(),
                since: None,
                until: None,
                most_games: 200,
            };
            let fetch = async |name| {
                let account = account(name);
                let answer = fetch_from_lichess(&client, &account, &ask, |_| {}).await?;
                Ok(answer.games)
            };
            let games = fetch("thibault").await.unwrap();
            assert!(games.len() > 100, "{}", games.len());
            assert!(games.iter().any(|game| game.opening.is_some()));
            let unknown = fetch("zzqqxxnotauser99").await;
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
