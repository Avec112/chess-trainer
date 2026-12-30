//! Looks up the ratings of the player's Accounts when they ask for it.

use std::time::{Duration, Instant};

use jiff::Timestamp;
use reqwest::{Client, ClientBuilder, StatusCode};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, State};
use trainer::{Account, Level, Rating, Site, Speed, Suggestion};

use crate::{
    Failure, SharedTrainer, games::no_connection, logged_failure, sites::Sites, with_trainer,
};

/// How long one lookup may take.
const TIME_LIMIT: Duration = Duration::from_secs(15);

/// Far more than either site sends about one player.
const SIZE_LIMIT: usize = 1024 * 1024;

/// Why an Account has no rating to show, or its games were not fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum LookupFailure {
    UnknownAccount,
    NoRating,
    TooManyRequests,
    NoConnection,
    /// The site answered with something the app does not understand.
    Site,
}

impl LookupFailure {
    /// What the status of an answer says. The rest of it is only worth reading
    /// if nothing failed.
    pub fn check(status: StatusCode) -> Result<(), Self> {
        match status {
            StatusCode::OK => Ok(()),
            StatusCode::NOT_FOUND | StatusCode::GONE => Err(Self::UnknownAccount),
            StatusCode::TOO_MANY_REQUESTS => Err(Self::TooManyRequests),
            _ => {
                eprintln!("a site answered {status}");
                Err(Self::Site)
            }
        }
    }
}

/// What a site says about one Account.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lookup {
    account: Account,
    rating: Option<FoundRating>,
    failure: Option<LookupFailure>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct FoundRating {
    speed: Speed,
    value: u32,
    level: Level,
    is_uncertain: bool,
}

/// The answer to which Level suits the player.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LevelSearch {
    lookups: Vec<Lookup>,
    /// `None` when no Account has a rating.
    suggestion: Option<Suggestion>,
}

impl LevelSearch {
    fn new(results: Vec<(Account, Result<Rating, LookupFailure>)>) -> Self {
        let ratings = results
            .iter()
            .filter_map(|(account, result)| Some((account.site(), result.ok()?)));
        let suggestion = Suggestion::from_ratings(ratings);
        let lookups = results
            .into_iter()
            .map(|(account, result)| Lookup {
                rating: result.ok().map(|rating| FoundRating {
                    speed: rating.speed,
                    value: rating.value,
                    level: rating.level(account.site()),
                    is_uncertain: rating.is_uncertain(),
                }),
                failure: result.err(),
                account,
            })
            .collect();
        Self {
            lookups,
            suggestion,
        }
    }
}

#[tauri::command]
pub fn accounts(trainer: SharedTrainer) -> Result<Vec<Account>, Failure> {
    with_trainer(&trainer, |trainer| trainer.accounts())
}

/// Returns whether the sites allow such a username. If not, nothing is added.
#[tauri::command]
pub fn add_account(trainer: SharedTrainer, site: Site, username: &str) -> Result<bool, Failure> {
    let Some(account) = Account::new(site, username) else {
        return Ok(false);
    };
    with_trainer(&trainer, |trainer| trainer.add_account(&account))?;
    Ok(true)
}

#[tauri::command]
pub fn remove_account(trainer: SharedTrainer, site: Site, username: &str) -> Result<(), Failure> {
    let account = Account::new(site, username).ok_or(Failure::Other)?;
    with_trainer(&trainer, |trainer| trainer.remove_account(&account))
}

/// Whether the app looks for new games of an Account by itself.
#[tauri::command]
pub fn set_kept_up_to_date(
    trainer: SharedTrainer,
    account: Account,
    on: bool,
) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| {
        trainer.set_kept_up_to_date(&account, on)
    })
}

/// An Account in the question about looking for new games.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AskedAccount {
    account: Account,
    /// Before the player answers.
    is_ticked: bool,
}

/// The question to those who upgrade: which Accounts to look for new games of.
/// `None` when it is answered.
#[tauri::command]
pub fn check_question(trainer: SharedTrainer) -> Result<Option<Vec<AskedAccount>>, Failure> {
    let question = with_trainer(&trainer, |trainer| trainer.check_question())?;
    let asked = |(account, is_ticked)| AskedAccount { account, is_ticked };
    Ok(question.map(|accounts| accounts.into_iter().map(asked).collect()))
}

#[tauri::command]
pub fn answer_check_question(trainer: SharedTrainer, ticked: Vec<Account>) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.answer_check_question(&ticked))
}

/// Looks up all the player's Accounts, one at a time as the sites ask for.
#[tauri::command]
pub async fn find_level(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    sites: State<'_, Sites>,
) -> Result<LevelSearch, Failure> {
    let accounts = with_trainer(&trainer, |trainer| trainer.accounts())?;
    let client = client(&app.package_info().version.to_string()).map_err(logged_failure)?;
    let fetch = |address: String| fetch(&client, address);
    Ok(search(accounts, &sites, Instant::now, fetch).await)
}

/// What a site answers.
type Answer = (StatusCode, Vec<u8>);

/// Asks about one Account at a time.
async fn search<F: Future<Output = reqwest::Result<Answer>>>(
    accounts: Vec<Account>,
    sites: &Sites,
    now: impl Fn() -> Instant,
    fetch: impl Fn(String) -> F,
) -> LevelSearch {
    let mut results = vec![];
    for account in accounts {
        let site = account.site();
        let ask = async { read_answer(site, fetch(address(&account)).await) };
        let result = sites.to(site).ask(&now, ask).await;
        results.push((account, result));
    }
    LevelSearch::new(results)
}

/// Tells the sites who asks, and where to reach us.
fn user_agent(version: &str) -> String {
    format!("chess-trainer/{version} (+https://github.com/Avec112/chess-trainer)")
}

/// Gives up on a lookup that takes too long.
fn client(version: &str) -> reqwest::Result<Client> {
    client_builder(version).timeout(TIME_LIMIT).build()
}

/// The same for everything the app asks the sites.
pub fn client_builder(version: &str) -> ClientBuilder {
    // The updater does the same, but may not have run yet. It only fails if
    // there is a provider already.
    #[expect(deprecated, reason = "the updater brings ring, and no other provider")]
    let provider = rustls::crypto::ring::default_provider();
    let _ = provider.install_default();
    Client::builder()
        .user_agent(user_agent(version))
        .https_only(true)
}

fn read_answer(site: Site, answer: reqwest::Result<Answer>) -> Result<Rating, LookupFailure> {
    let (status, body) = answer.map_err(|error| {
        eprintln!("could not look up an account: {error}");
        LookupFailure::NoConnection
    })?;
    read_rating(site, status, &body)
}

/// A username only has characters that are safe in an address.
fn address(account: &Account) -> String {
    // Chess.com redirects names with upper case letters.
    let username = account.username().to_ascii_lowercase();
    match account.site() {
        Site::Lichess => format!("https://lichess.org/api/user/{username}?profile=false"),
        Site::ChessCom => format!("https://api.chess.com/pub/player/{username}/stats"),
    }
}

/// An answer that is too long is cut off, and then cannot be read. Of a refusal
/// only the status matters, so it counts even if the rest never arrives.
async fn fetch(client: &Client, address: String) -> reqwest::Result<Answer> {
    let mut response = client.get(address).send().await?;
    if response.status() != StatusCode::OK {
        return Ok((response.status(), vec![]));
    }
    let mut body = vec![];
    while let Some(chunk) = response.chunk().await? {
        body.extend_from_slice(&chunk);
        if body.len() > SIZE_LIMIT {
            body.truncate(SIZE_LIMIT);
            break;
        }
    }
    Ok((response.status(), body))
}

fn read_rating(site: Site, status: StatusCode, body: &[u8]) -> Result<Rating, LookupFailure> {
    LookupFailure::check(status)?;
    let ratings = match site {
        Site::Lichess => serde_json::from_slice(body).map(LichessUser::ratings),
        Site::ChessCom => serde_json::from_slice(body).map(ChessComStats::ratings),
    };
    let ratings = ratings.map_err(|error| {
        eprintln!("could not read the answer from a site: {error}");
        LookupFailure::Site
    })?;
    Rating::most_played(ratings.into_iter().flatten()).ok_or(LookupFailure::NoRating)
}

/// When a player on Lichess made the account. `None` if Lichess does not say.
pub async fn lichess_joined(
    client: &Client,
    account: &Account,
) -> Result<Option<Timestamp>, LookupFailure> {
    let answer = fetch(client, address(account)).await;
    let (status, body) = answer.map_err(no_connection)?;
    read_joined(status, &body)
}

fn read_joined(status: StatusCode, body: &[u8]) -> Result<Option<Timestamp>, LookupFailure> {
    LookupFailure::check(status)?;
    let user: LichessUser = serde_json::from_slice(body).map_err(|error| {
        eprintln!("could not read the answer from Lichess: {error}");
        LookupFailure::Site
    })?;
    Ok(user
        .created_at
        .and_then(|at| Timestamp::from_millisecond(at).ok()))
}

/// The parts the app uses of a user on Lichess. A closed account has no ratings.
#[derive(Deserialize)]
struct LichessUser {
    #[serde(default)]
    perfs: LichessRatings,
    /// Milliseconds since 1970.
    #[serde(rename = "createdAt")]
    created_at: Option<i64>,
}

#[derive(Default, Deserialize)]
struct LichessRatings {
    blitz: Option<LichessRating>,
    rapid: Option<LichessRating>,
}

#[derive(Deserialize)]
struct LichessRating {
    games: u32,
    rating: u32,
    rd: u32,
}

impl LichessUser {
    fn ratings(self) -> [Option<Rating>; 2] {
        let rating = |speed, found: Option<LichessRating>| {
            found.map(|found| Rating {
                speed,
                value: found.rating,
                deviation: Some(found.rd),
                games: found.games,
            })
        };
        [
            rating(Speed::Blitz, self.perfs.blitz),
            rating(Speed::Rapid, self.perfs.rapid),
        ]
    }
}

/// The parts the app uses of a player's statistics on Chess.com.
#[derive(Deserialize)]
struct ChessComStats {
    chess_blitz: Option<ChessComRating>,
    chess_rapid: Option<ChessComRating>,
}

#[derive(Deserialize)]
struct ChessComRating {
    last: ChessComLast,
    record: ChessComRecord,
}

#[derive(Deserialize)]
struct ChessComLast {
    rating: u32,
    rd: Option<u32>,
}

#[derive(Deserialize)]
struct ChessComRecord {
    win: u32,
    loss: u32,
    draw: u32,
}

impl ChessComStats {
    fn ratings(self) -> [Option<Rating>; 2] {
        let rating = |speed, found: Option<ChessComRating>| {
            found.map(|ChessComRating { last, record }| Rating {
                speed,
                value: last.rating,
                deviation: last.rd,
                games: record
                    .win
                    .saturating_add(record.loss)
                    .saturating_add(record.draw),
            })
        };
        [
            rating(Speed::Blitz, self.chess_blitz),
            rating(Speed::Rapid, self.chess_rapid),
        ]
    }
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use super::*;

    /// Shortened answers from the sites, as they were in December 2026.
    const LICHESS: &str = r#"{"id":"someone","username":"Someone","perfs":{
        "bullet":{"games":7484,"rating":1807,"rd":105,"prog":22},
        "blitz":{"games":36,"rating":1277,"rd":147,"prog":10,"prov":true},
        "rapid":{"games":1002,"rating":1434,"rd":45,"prog":18},
        "puzzle":{"games":6022,"rating":1934,"rd":73,"prog":0},
        "storm":{"runs":44,"score":33}},"createdAt":1290415680000}"#;
    const CHESS_COM: &str = r#"{
        "chess_daily":{"last":{"rating":1239,"date":1770563021,"rd":103},"record":{"win":73,"loss":11,"draw":4,"time_per_move":32755,"timeout_percent":0}},
        "chess_rapid":{"last":{"rating":838,"date":1797608835,"rd":50},"best":{"rating":927,"date":1645902514,"game":"https://www.chess.com/game/live/1"},"record":{"win":20,"loss":69,"draw":2}},
        "chess_blitz":{"last":{"rating":640,"date":1798062099,"rd":28},"record":{"win":60,"loss":30,"draw":2}},
        "fide":0,"tactics":{},"puzzle_rush":{}}"#;

    fn account(site: Site, username: &str) -> Account {
        Account::new(site, username).unwrap()
    }

    fn read(site: Site, body: &str) -> Result<Rating, LookupFailure> {
        read_rating(site, StatusCode::OK, body.as_bytes())
    }

    #[test]
    fn the_most_played_rating_is_read_from_each_site() {
        let lichess = Rating {
            speed: Speed::Rapid,
            value: 1434,
            deviation: Some(45),
            games: 1002,
        };
        let chess_com = Rating {
            speed: Speed::Blitz,
            value: 640,
            deviation: Some(28),
            games: 92,
        };
        assert_eq!(read(Site::Lichess, LICHESS), Ok(lichess));
        assert_eq!(read(Site::ChessCom, CHESS_COM), Ok(chess_com));
    }

    #[test]
    fn lichess_says_when_the_account_was_made() {
        let read = |body: &str| read_joined(StatusCode::OK, body.as_bytes());
        let made = read(r#"{"id":"someone","createdAt":1290415680000}"#);
        let made = made.unwrap().unwrap();
        assert_eq!(made.as_millisecond(), 1_290_415_680_000);
        // Not known, which is no failure.
        assert_eq!(read(r#"{"id":"someone"}"#), Ok(None));
        assert_eq!(read("<html>"), Err(LookupFailure::Site));
    }

    #[test]
    fn chess_com_may_leave_out_the_deviation() {
        let body = r#"{"chess_rapid":{"last":{"rating":1904,"date":1794242268},"record":{"win":27,"loss":12,"draw":1}}}"#;
        let rating = read(Site::ChessCom, body).unwrap();
        assert_eq!((rating.value, rating.deviation), (1904, None));
    }

    #[test]
    fn accounts_without_blitz_and_rapid_have_no_rating() {
        let closed = r#"{"id":"someone","username":"Someone","disabled":true}"#;
        let unplayed = r#"{"perfs":{"blitz":{"games":0,"rating":1500,"rd":500,"prov":true}}}"#;
        for (site, body) in [
            (Site::Lichess, closed),
            (Site::Lichess, unplayed),
            (Site::ChessCom, "{}"),
        ] {
            assert_eq!(read(site, body), Err(LookupFailure::NoRating), "{body}");
        }
    }

    #[test]
    fn each_kind_of_refusal_has_its_own_failure() {
        for (status, failure) in [
            (StatusCode::NOT_FOUND, LookupFailure::UnknownAccount),
            (
                StatusCode::TOO_MANY_REQUESTS,
                LookupFailure::TooManyRequests,
            ),
            (StatusCode::FORBIDDEN, LookupFailure::Site),
            (StatusCode::BAD_GATEWAY, LookupFailure::Site),
        ] {
            for site in [Site::Lichess, Site::ChessCom] {
                assert_eq!(read_rating(site, status, b"{}"), Err(failure));
            }
        }
        assert_eq!(
            read(Site::Lichess, "<html>"),
            Err(LookupFailure::Site),
            "not what was asked for"
        );
    }

    #[test]
    fn the_address_has_the_name_in_lower_case() {
        assert_eq!(
            address(&account(Site::Lichess, "Some_One")),
            "https://lichess.org/api/user/some_one?profile=false"
        );
        assert_eq!(
            address(&account(Site::ChessCom, "Some-One")),
            "https://api.chess.com/pub/player/some-one/stats"
        );
    }

    #[test]
    fn a_failed_account_does_not_hide_the_others() {
        let search = LevelSearch::new(vec![
            (
                account(Site::Lichess, "nobody"),
                Err(LookupFailure::UnknownAccount),
            ),
            (
                account(Site::ChessCom, "someone"),
                read(Site::ChessCom, CHESS_COM),
            ),
        ]);
        let json = serde_json::to_value(&search).unwrap();
        assert_eq!(
            json,
            serde_json::json!({
                "lookups": [
                    {
                        "account": { "site": "lichess", "username": "nobody" },
                        "rating": null,
                        "failure": "unknownAccount",
                    },
                    {
                        "account": { "site": "chess-com", "username": "someone" },
                        "rating": {
                            "speed": "blitz",
                            "value": 640,
                            "level": "improving",
                            "isUncertain": false,
                        },
                        "failure": null,
                    },
                ],
                "suggestion": { "level": "improving", "isUncertain": false },
            })
        );
    }

    /// Searches with one Account on each site and returns the failures. Every
    /// request is written to `asked`, and Lichess answers `status`.
    fn search_at(
        now: Instant,
        sites: &Sites,
        status: StatusCode,
        asked: &RefCell<Vec<String>>,
    ) -> Vec<Option<LookupFailure>> {
        let accounts = vec![
            account(Site::Lichess, "someone"),
            account(Site::ChessCom, "someone"),
        ];
        let search = search(
            accounts,
            sites,
            || now,
            |address: String| {
                let answer = if address.starts_with("https://lichess.org/") {
                    (status, LICHESS.into())
                } else {
                    (StatusCode::OK, CHESS_COM.into())
                };
                asked.borrow_mut().push(address);
                std::future::ready(Ok(answer))
            },
        );
        let search = tauri::async_runtime::block_on(search);
        search.lookups.iter().map(|lookup| lookup.failure).collect()
    }

    #[test]
    fn lichess_is_left_alone_for_a_minute_after_a_refusal() {
        let refused = [Some(LookupFailure::TooManyRequests), None];
        let sites = Sites::default();
        let start = Instant::now();
        let asked = RefCell::new(vec![]);
        let search = |seconds, status| {
            asked.borrow_mut().clear();
            let now = start + Duration::from_secs(seconds);
            let failures = search_at(now, &sites, status, &asked);
            (failures, asked.borrow().len())
        };
        let (failures, requests) = search(0, StatusCode::TOO_MANY_REQUESTS);
        assert_eq!((failures.as_slice(), requests), (refused.as_slice(), 2));
        let (failures, requests) = search(59, StatusCode::OK);
        assert_eq!(
            (failures.as_slice(), requests),
            (refused.as_slice(), 1),
            "only Chess.com is asked"
        );
        let (failures, requests) = search(60, StatusCode::OK);
        assert_eq!((failures, requests), (vec![None, None], 2));
    }

    #[test]
    fn other_failures_do_not_stop_the_next_search() {
        let sites = Sites::default();
        let now = Instant::now();
        for status in [StatusCode::NOT_FOUND, StatusCode::BAD_GATEWAY] {
            let asked = RefCell::default();
            search_at(now, &sites, status, &asked);
            search_at(now, &sites, StatusCode::OK, &asked);
            assert_eq!(asked.borrow().len(), 4, "{status}");
        }
    }

    #[test]
    fn the_sites_can_see_where_the_app_comes_from() {
        assert_eq!(
            user_agent("1.2.3"),
            "chess-trainer/1.2.3 (+https://github.com/Avec112/chess-trainer)"
        );
    }

    /// Run it by hand: `cargo test -p chess-trainer -- --ignored`. The names
    /// belong to the founders of the two sites.
    #[test]
    #[ignore = "asks the sites on the network"]
    fn both_sites_answer() {
        tauri::async_runtime::block_on(async {
            let client = client("test").unwrap();
            for (site, username) in [(Site::Lichess, "thibault"), (Site::ChessCom, "erik")] {
                let look_up = async |username| {
                    let address = address(&account(site, username));
                    read_answer(site, fetch(&client, address).await)
                };
                let rating = look_up(username).await;
                assert!(rating.is_ok(), "{site:?}: {rating:?}");
                let unknown = look_up("zzqqxxnotauser99").await;
                assert_eq!(unknown, Err(LookupFailure::UnknownAccount));
            }
        });
    }

    #[test]
    #[ignore = "asks Lichess on the network"]
    fn lichess_tells_when_an_account_was_made() {
        tauri::async_runtime::block_on(async {
            let client = client("test").unwrap();
            let thibault = account(Site::Lichess, "thibault");
            let joined = lichess_joined(&client, &thibault).await.unwrap().unwrap();
            assert!(joined.to_string().starts_with("2010-"), "{joined}");
        });
    }
}
