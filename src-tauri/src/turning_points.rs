//! Goes through the newest games of the Selection when the player asks for it:
//! the Engine judges them, and the Trainer keeps the Turning Points it finds. It
//! takes the games that are kept, and asks a site for more only when the Selection
//! reaches further back. Those from Lichess are thrown away afterwards, since they
//! would leave holes among the kept ones.

use std::{
    io,
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};

use reqwest::Client;
use serde::Serialize;
use tauri::{AppHandle, Manager, State, async_runtime::spawn_blocking, ipc::Channel};
use tokio::{pin, select};
use trainer::{
    Account, Care, Explored, FetchKind, FetchedGame, GAMES_IN_RUN, Game, Judge, JudgedLine,
    Judging, LichessAsk, MOST_MONTHS, Score, Selection, Site, Stopped, Trainer, TurningPoint,
    TurningPointsScreen, Unjudged, lichess_more,
};

use crate::{
    Failure, SharedTrainer,
    accounts::LookupFailure,
    chess_com,
    engine::{self, Engine, KeptEngine, Line},
    games::{self, Failed, GameLookup, LichessAnswer},
    logged_failure,
    maia::KeptMaia,
    sites::Sites,
    stockfish::{self, EngineUse},
    with_trainer,
};

/// The most times Lichess is asked for the games of an Account in a run.
const MOST_ASKS: usize = 3;

/// The sites whose games are gone through. The Accounts on a site that is taken
/// out are left alone, and the site is not asked.
const SITES: [Site; 2] = [Site::Lichess, Site::ChessCom];

/// How far it has come: which game of how many. Both are 0 while the games of
/// the Account are fetched.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Progress {
    account: Account,
    game: usize,
    games: usize,
    /// How far the Engine has come within the game. Both are 0 until it has
    /// begun on it.
    step: usize,
    steps: usize,
    /// For the games of this Account. `None` until one of them is done.
    seconds_left: Option<u64>,
}

/// How far the Engine has come with the games of an Account.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
struct Step {
    /// Counted from 1.
    game: usize,
    step: usize,
    steps: usize,
    seconds_left: Option<u64>,
}

/// What the Engine got done with the games of an Account.
#[derive(Debug, Default, PartialEq, Eq)]
struct Judged {
    games: usize,
    /// Those the page shows at the player's Level.
    turning_points: usize,
    /// It stopped before the last game.
    is_stopped: bool,
}

/// How it went. What was done before it ended is kept.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    /// The Accounts that were reached before the end.
    lookups: Vec<GameLookup>,
    /// The Accounts with more months to fetch the next time.
    limits: Vec<Limit>,
    /// The Engine is not fetched, did not start, or gave up.
    engine_failed: bool,
    /// The games that were gone through.
    games: usize,
    /// The Turning Points it found that the page shows at the player's Level.
    turning_points: usize,
}

/// How far back a run came for an Account on Chess.com, when it gave up before
/// it had found as many games as it takes.
#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Limit {
    account: Account,
    /// The oldest month it fetched, written `2024-03`.
    month: String,
}

/// The games of an Account to go through, the newest first.
#[derive(Debug, Default)]
struct Found {
    games: Vec<FetchedGame>,
    /// The month of a `Limit`.
    limit: Option<String>,
    /// Why there may be more. The games are gone through all the same.
    failure: Option<LookupFailure>,
}

#[tauri::command]
pub fn turning_points(trainer: SharedTrainer) -> Result<TurningPointsScreen, Failure> {
    with_trainer(&trainer, |trainer| trainer.turning_points())
}

/// `false`, and nothing changes, if the period makes no sense.
#[tauri::command]
pub fn set_selection(trainer: SharedTrainer, selection: Selection) -> Result<bool, Failure> {
    with_trainer(&trainer, |trainer| trainer.set_selection(&selection))
}

/// Looks for new games, takes the newest of the Selection that are not gone
/// through, and lets the Engine judge them, one at a time. Ends early if the
/// player cancels or the Engine gives up.
#[tauri::command]
pub async fn go_through_games(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    sites: State<'_, Sites>,
    engine_use: State<'_, EngineUse>,
    on_progress: Channel<Progress>,
) -> Result<Run, Failure> {
    let running = engine_use
        .0
        .start()
        .ok_or_else(|| logged_failure("the engine is in use already"))?;
    let selection = with_trainer(&trainer, |trainer| trainer.selection())?;
    let client = games::client(&app)?;
    // Before any site is asked: its answer is of no use without the Engine.
    let cores = with_trainer(&trainer, |trainer| trainer.engine_cores())?;
    let computer = engine::computer_threads();
    let Some(engine) = start_engine(&app, engine::threads_for(cores, computer)).await? else {
        return Ok(Run {
            engine_failed: true,
            ..Run::default()
        });
    };
    let engine = Arc::new(Mutex::new(engine));
    let stop = Arc::new(AtomicBool::new(false));
    let report = move |account: &Account, games, at: Step| {
        // It goes on even if its progress cannot be shown.
        let _ = on_progress.send(Progress {
            account: account.clone(),
            game: at.game,
            games,
            step: at.step,
            steps: at.steps,
            seconds_left: at.seconds_left,
        });
    };
    let fetch = |account: Account| {
        report(&account, 0, Step::default());
        let (client, trainer, sites) = (&client, &trainer, &sites);
        let selection = &selection;
        async move { find_games(client, trainer, sites, &account, selection).await }
    };
    // The Engine thinks on a thread of its own. The Trainer is only locked there
    // while a game is stored.
    let judge = |account: Account, games: Vec<FetchedGame>| {
        let (app, engine) = (app.clone(), engine.clone());
        let (stop, report) = (stop.clone(), report.clone());
        let judging = spawn_blocking(move || {
            let trainer: SharedTrainer = app.state();
            let mut engine = engine.lock().map_err(logged_failure)?;
            let save = |game: &FetchedGame, found: &[TurningPoint]| {
                with_trainer(&trainer, |trainer| {
                    trainer.save_gone_through(&account, game.ended_at, game.speed, found)?;
                    trainer.shown(found)
                })
            };
            let find = |game: &FetchedGame, reached: &mut dyn FnMut(usize, usize)| {
                // A new choice of cores counts from the next game. If it cannot
                // be read, storing the game fails too, and ends the run.
                let cores = with_trainer(&trainer, |trainer| trainer.engine_cores());
                let threads = engine::threads_for(cores.unwrap_or(None), computer);
                find(&mut engine, &stop, game, threads, reached)
            };
            go_through(&games, find, save, |at| report(&account, games.len(), at))
        });
        async { judging.await.map_err(logged_failure)? }
    };
    let cancelled = running.cancel.notified();
    let run = go_through_accounts(&selection, cancelled, &stop, fetch, judge).await;
    // Quitting can take a second, which a thread like this one must not wait
    // for. It has quit before `running` lets the Engine be removed.
    let _ = spawn_blocking(move || drop(engine)).await;
    run
}

/// Goes through the games of one Account at a time: `fetch` finds them, and
/// `judge` tells what the Engine got done. It stops before the last game when
/// `stop` is set.
async fn go_through_accounts<F, J>(
    selection: &Selection,
    cancelled: impl Future<Output = ()>,
    stop: &AtomicBool,
    fetch: impl Fn(Account) -> F,
    judge: impl Fn(Account, Vec<FetchedGame>) -> J,
) -> Result<Run, Failure>
where
    F: Future<Output = Result<Found, Failure>>,
    J: Future<Output = Result<Judged, Failure>>,
{
    let mut run = Run::default();
    let mut accounts = selection.accounts.clone();
    accounts.retain(|account| SITES.contains(&account.site()) && !selection.speeds.is_empty());
    pin!(cancelled);
    for account in accounts {
        let found = select! {
            biased;
            () = &mut cancelled => break,
            found = fetch(account.clone()) => found,
        };
        let Found {
            games,
            limit,
            failure,
        } = found?;
        if let Some(month) = limit {
            let account = account.clone();
            run.limits.push(Limit { account, month });
        }
        let judging = judge(account.clone(), games);
        pin!(judging);
        let judged = select! {
            biased;
            () = &mut cancelled => {
                stop.store(true, Ordering::Relaxed);
                judging.await
            }
            judged = &mut judging => judged,
        };
        let Judged {
            games,
            turning_points,
            is_stopped,
        } = judged?;
        run.games += games;
        run.turning_points += turning_points;
        run.lookups.push(GameLookup { account, failure });
        // The Engine gave up, unless it was the player who stopped it.
        let is_cancelled = stop.load(Ordering::Relaxed);
        run.engine_failed = is_stopped && !is_cancelled;
        if is_stopped || is_cancelled {
            break;
        }
    }
    Ok(run)
}

/// Stops going through games, if that is what the Engine is used for.
#[tauri::command]
pub fn cancel_going_through(engine_use: State<EngineUse>) {
    engine_use.0.cancel();
}

/// Where the player comes by trying moves from a Turning Point, written as
/// `e2e4` for both sides in turn. The Engine judges the position when what is
/// stored does not, unless it is in use. `None` if there is no such Turning
/// Point, or a move is not legal. Without `judges` the Engine is not asked, so
/// the answer comes at once, and is not judged unless it is `Judging::Stored`.
#[tauri::command]
pub async fn explore_turning_point(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    engine_use: State<'_, EngineUse>,
    id: i64,
    moves: Vec<String>,
    judges: bool,
) -> Result<Option<Explored>, Failure> {
    let explored = with_trainer(&trainer, |trainer| {
        trainer.explore_turning_point(id, &moves)
    })?;
    let (explored, unjudged) = match explored {
        Some((explored, Some(unjudged))) if judges => (explored, unjudged),
        known => return Ok(known.map(|(explored, _)| explored)),
    };
    let judged = judge_unless_in_use(&app, &engine_use, &unjudged, Care::Careful).await?;
    Ok(Some(explored.with_judgement(&unjudged, judged)))
}

/// The Engine's lines in a position the player waits for, unless the Engine is in
/// use. Otherwise why there are none.
pub async fn judge_unless_in_use(
    app: &AppHandle,
    engine_use: &EngineUse,
    unjudged: &Unjudged,
    care: Care,
) -> Result<Result<Vec<JudgedLine>, Judging>, Failure> {
    let Some(_running) = engine_use.0.start() else {
        return Ok(Err(Judging::Busy));
    };
    let program = stockfish::installed(&stockfish::folder(app)?);
    let (app, position) = (app.clone(), unjudged.position());
    // The Engine thinks on a thread of its own.
    let judging = spawn_blocking(move || {
        let kept = app.state::<KeptEngine>();
        judge_one(&kept, program.as_deref(), &position, care)
    });
    judging.await.map_err(logged_failure)
}

/// Lets the Engine that judges the moves tried quit, and Maia-3 go, when the player leaves the
/// board.
#[tauri::command]
pub async fn quit_engine(app: AppHandle) -> Result<(), Failure> {
    // It may be judging, which a thread like this one must not wait for.
    let quitting = spawn_blocking(move || {
        app.state::<KeptEngine>().quit();
        app.state::<KeptMaia>().forget();
    });
    quitting.await.map_err(logged_failure)
}

/// The Engine's lines in one position. Otherwise why there are none: the Engine
/// is not on the computer, or it does not start or answer.
pub fn judge_one(
    kept: &KeptEngine,
    program: Option<&Path>,
    position: &str,
    care: Care,
) -> Result<Vec<JudgedLine>, Judging> {
    let program = program.ok_or(Judging::NoEngine)?;
    // One position the player waits for: as fast as before there was a choice.
    let threads = engine::threads_before_the_choice(engine::computer_threads());
    let judged = kept.with(program, threads, |engine| {
        let mut judge = EngineJudge {
            ask: |position: &str, nodes, lines| engine.judge(position, nodes, lines),
            stop: &AtomicBool::new(false),
            reached: |_, _| {},
        };
        judge.judge(position, care)
    });
    let judged = judged.map_err(|error| {
        eprintln!("could not start the engine: {error}");
        Judging::Busy
    })?;
    judged.map_err(|Stopped| Judging::Busy)
}

/// The Engine for a run. The one that judges the moves tried quits first.
/// `None` if the Engine is not fetched, or does not start.
async fn start_engine(app: &AppHandle, threads: usize) -> Result<Option<Engine>, Failure> {
    let Some(program) = stockfish::installed(&stockfish::folder(app)?) else {
        return Ok(None);
    };
    let app = app.clone();
    let started = spawn_blocking(move || {
        app.state::<KeptEngine>().quit();
        Engine::start(&program, threads)
    });
    let started = started.await.map_err(logged_failure)?;
    Ok(started
        .inspect_err(|error| eprintln!("could not start the engine: {error}"))
        .ok())
}

/// The games of an Account that a run goes through.
async fn find_games(
    client: &Client,
    trainer: &Mutex<Result<Trainer, Failure>>,
    sites: &Sites,
    account: &Account,
    selection: &Selection,
) -> Result<Found, Failure> {
    let check = games::fetch_games(client, trainer, account, FetchKind::Check, |_, _| {});
    let further = async {
        match account.site() {
            Site::Lichess => {
                let get_games =
                    async |ask| games::fetch_from_lichess(client, account, &ask, |_| {}).await;
                from_lichess(trainer, account, selection, get_games).await
            }
            Site::ChessCom => {
                let months = chess_com::months(client, account);
                let get_month =
                    async |month: String| chess_com::get_month(client, account, &month).await;
                from_chess_com(trainer, account, selection, months, get_month).await
            }
        }
    };
    find_in_turn(trainer, sites, account, selection, check, further).await
}

/// Takes the kept games after the `check`, and asks for those `further` back only
/// if they are needed. Whichever fails, the kept games are gone through.
async fn find_in_turn(
    trainer: &Mutex<Result<Trainer, Failure>>,
    sites: &Sites,
    account: &Account,
    selection: &Selection,
    check: impl Future<Output = Result<bool, Failed>>,
    further: impl Future<Output = Result<Found, Failed>>,
) -> Result<Found, Failure> {
    let found = async {
        games::ask_in_turn(sites, account.site(), check).await?;
        let reaches_further = with_trainer(trainer, |trainer| {
            trainer.reaches_further(account, selection)
        })?;
        if reaches_further {
            let found = games::ask_in_turn(sites, account.site(), further).await?;
            return Ok(Some(found));
        }
        Ok(None)
    };
    let failure = match found.await {
        Ok(Some(found)) => return Ok(found),
        Ok(None) => None,
        Err(Failed::Site(failure)) => Some(failure),
        Err(Failed::Trainer(failure)) => return Err(failure),
    };
    let games = with_trainer(trainer, |trainer| {
        trainer.kept_to_go_through(account, selection)
    })?;
    Ok(Found {
        games,
        limit: None,
        failure,
    })
}

/// The kept games together with older ones from Lichess.
async fn from_lichess<F: Future<Output = Result<LichessAnswer, LookupFailure>>>(
    trainer: &Mutex<Result<Trainer, Failure>>,
    account: &Account,
    selection: &Selection,
    get_games: impl Fn(LichessAsk) -> F,
) -> Result<Found, Failed> {
    let mut ask = with_trainer(trainer, |trainer| trainer.lichess_ask(account, selection))?;
    let mut asked = 1;
    loop {
        let answer = get_games(ask.clone()).await?;
        let games = with_trainer(trainer, |trainer| {
            trainer.to_go_through(account, selection, answer.games)
        })?;
        match lichess_more(ask.most_games, answer.lines, games.len()) {
            Some(most_games) if asked < MOST_ASKS => ask.most_games = most_games,
            _ => {
                return Ok(Found {
                    games,
                    ..Found::default()
                });
            }
        }
        asked += 1;
    }
}

/// The kept games, after months further back are added to them. Keeps each month
/// before the next is fetched, so that no month that is over is fetched again,
/// whatever happens then.
async fn from_chess_com<F: Future<Output = Result<Vec<FetchedGame>, LookupFailure>>>(
    trainer: &Mutex<Result<Trainer, Failure>>,
    account: &Account,
    selection: &Selection,
    months: impl Future<Output = Result<Vec<String>, LookupFailure>>,
    get_month: impl Fn(String) -> F,
) -> Result<Found, Failed> {
    let months = months.await?;
    if let Some(first) = months.iter().min() {
        with_trainer(trainer, |trainer| trainer.set_first_month(account, first))?;
    }
    let mut fetched = vec![];
    while let Some(month) = with_trainer(trainer, |trainer| {
        trainer.next_month(account, selection, &months, &fetched)
    })? {
        let games = get_month(month.clone()).await?;
        with_trainer(trainer, |trainer| {
            trainer.keep_month(account, &month, &games)
        })?;
        fetched.push(month);
    }
    with_trainer(trainer, |trainer| {
        let games = trainer.kept_to_go_through(account, selection)?;
        let mut limit = None;
        if let [before @ .., oldest] = &fetched[..]
            && fetched.len() == MOST_MONTHS
            && games.len() < GAMES_IN_RUN
            // The oldest is kept for good, so with one fetch to spare the next
            // is one further back, if there is any.
            && trainer
                .next_month(account, selection, &months, before)?
                .is_some()
        {
            limit = Some(oldest.clone());
        }
        Ok(Found {
            games,
            limit,
            failure: None,
        })
    })
    .map_err(Failed::Trainer)
}

/// Finds the Turning Points in one game at a time and stores them before the
/// next, so that the games that are done are kept whatever happens then.
/// Tells where it is when a game begins and as the Engine comes further in it.
fn go_through(
    games: &[FetchedGame],
    mut find: impl FnMut(
        &FetchedGame,
        &mut dyn FnMut(usize, usize),
    ) -> Result<Vec<TurningPoint>, Stopped>,
    // Returns how many of the Turning Points the page shows.
    save: impl Fn(&FetchedGame, &[TurningPoint]) -> Result<usize, Failure>,
    report: impl Fn(Step),
) -> Result<Judged, Failure> {
    let started = Instant::now();
    let mut judged = Judged::default();
    for (done, game) in games.iter().enumerate() {
        // Once a game: worked out again within one, it would only grow.
        let seconds_left = seconds_left(started.elapsed(), done, games.len());
        let mut reached = |step, steps| {
            report(Step {
                game: done + 1,
                step,
                steps,
                seconds_left,
            });
        };
        reached(0, 0);
        let Ok(found) = find(game, &mut reached) else {
            judged.is_stopped = true;
            break;
        };
        judged.turning_points += save(game, &found)?;
        judged.games += 1;
    }
    Ok(judged)
}

/// How long the rest of the games take if they take as long as those that are
/// done did together. `None` until one is done.
fn seconds_left(elapsed: Duration, done: usize, games: usize) -> Option<u64> {
    let left = games.saturating_sub(done) as u64;
    (done > 0).then(|| elapsed.as_secs() * left / done as u64)
}

/// The Turning Points in a game, as the Engine judges it with so many threads.
/// `reached` is told how far it has come in the game.
fn find(
    engine: &mut Engine,
    stop: &AtomicBool,
    game: &FetchedGame,
    threads: usize,
    reached: &mut dyn FnMut(usize, usize),
) -> Result<Vec<TurningPoint>, Stopped> {
    engine.set_threads(threads).map_err(gave_up)?;
    engine.new_game().map_err(gave_up)?;
    let ask = |position: &str, nodes, lines| engine.judge(position, nodes, lines);
    // The Opening and the day say nothing about its Turning Points.
    let game = Game {
        side: game.side,
        moves: &game.moves,
        opening: None,
        result: game.result,
        played_on: None,
    };
    let mut judge = EngineJudge { ask, stop, reached };
    trainer::turning_points(&game, &mut judge)
}

/// The Engine as the Trainer asks it, until `stop` is set. The Engine cannot be
/// stopped while it judges a position, which takes less than a second.
struct EngineJudge<'a, A, R> {
    /// Judges a position with so many positions searched and lines returned.
    ask: A,
    stop: &'a AtomicBool,
    /// Told how far a game has come.
    reached: R,
}

impl<A, R> Judge for EngineJudge<'_, A, R>
where
    A: FnMut(&str, u32, u32) -> io::Result<Vec<Line>>,
    R: FnMut(usize, usize),
{
    fn reached(&mut self, step: usize, steps: usize) {
        (self.reached)(step, steps);
    }

    fn judge(&mut self, position: &str, care: Care) -> Result<Vec<JudgedLine>, Stopped> {
        if self.stop.load(Ordering::Relaxed) {
            return Err(Stopped);
        }
        let lines = (self.ask)(position, care.nodes(), care.lines()).map_err(gave_up)?;
        let judged = lines.into_iter().map(|line| JudgedLine {
            score: match line.score {
                engine::Score::Pawns(hundredths) => Score::Pawns(hundredths),
                engine::Score::Mate(moves) => Score::Mate(moves),
            },
            moves: line.moves,
        });
        Ok(judged.collect())
    }
}

fn gave_up(error: io::Error) -> Stopped {
    eprintln!("the engine gave up: {error}");
    Stopped
}

#[cfg(test)]
mod tests {
    use std::{
        cell::{Cell, RefCell},
        future::{pending, ready},
        path::Path,
        time::Duration,
    };

    use jiff::{Timestamp, tz::TimeZone};
    use serde_json::json;
    use tauri::async_runtime::block_on;
    use trainer::{
        Answer, Ending, Environment, ExerciseKind, Gain, GameResult, Side, Speed, Verdict,
    };

    use super::*;
    use crate::games::tests::with_account;

    fn game(side: Side, moves: &str, ended_at: i64) -> FetchedGame {
        FetchedGame {
            address: format!("https://example.test/{ended_at}"),
            ended_at: Timestamp::from_second(ended_at).unwrap(),
            speed: Speed::Blitz,
            side,
            result: GameResult::Lost,
            ending: Ending::Other,
            rating: None,
            opponent_rating: None,
            opening: None,
            moves: moves.into(),
        }
    }

    fn ended(at: i64) -> FetchedGame {
        game(Side::White, "e4 e5", at)
    }

    /// The middle of a month written `2024-03`, in every time zone.
    fn middle_of(month: &str) -> i64 {
        let at: Timestamp = format!("{month}-15T12:00:00Z").parse().unwrap();
        at.as_second()
    }

    /// So many months before 2026, written `2025-12`, the newest first.
    fn months_before_2026(count: i16) -> Vec<String> {
        let month = |back| format!("{}-{:02}", 2025 - back / 12, 12 - back % 12);
        (0..count).map(month).collect()
    }

    fn selection(trainer: &Mutex<Result<Trainer, Failure>>) -> Selection {
        with_trainer(trainer, |trainer| trainer.selection()).unwrap()
    }

    /// A run where the Engine finds nothing in any game, and when the games it
    /// was given ended.
    fn run<F: Future<Output = Result<Found, Failure>>>(
        selection: &Selection,
        fetch: impl Fn(Account) -> F,
    ) -> (Run, Vec<i64>) {
        let judged = RefCell::new(vec![]);
        let judge = |_, games: Vec<FetchedGame>| {
            let find = |_: &FetchedGame, _: &mut dyn FnMut(usize, usize)| Ok(vec![]);
            let save = |game: &FetchedGame, _: &[TurningPoint]| {
                judged.borrow_mut().push(game.ended_at.as_second());
                Ok(0)
            };
            ready(go_through(&games, find, save, |_| {}))
        };
        let stop = AtomicBool::new(false);
        let running = go_through_accounts(selection, pending(), &stop, fetch, judge);
        let run = block_on(running).unwrap();
        (run, judged.into_inner())
    }

    /// The games of a run whose check has nothing to do, such as after one that
    /// just failed.
    async fn find_without_check(
        trainer: &Mutex<Result<Trainer, Failure>>,
        account: &Account,
        selection: &Selection,
        further: impl Future<Output = Result<Found, Failed>>,
    ) -> Result<Found, Failure> {
        let (sites, check) = (Sites::default(), ready(Ok(false)));
        find_in_turn(trainer, &sites, account, selection, check, further).await
    }

    /// Checks an Account on Lichess that has so many games, one a day, the last
    /// one on 15 December. Returns when they ended.
    fn keep(trainer: &Mutex<Result<Trainer, Failure>>, account: &Account, count: i64) -> Vec<i64> {
        let last = Timestamp::from_second(middle_of("2026-12")).unwrap();
        let ends: Vec<_> = (0..count)
            .map(|day| last.as_second() - day * 24 * 60 * 60)
            .collect();
        with_trainer(trainer, |trainer| {
            let mut fetching = trainer
                .start_game_fetch(account, FetchKind::Check)?
                .unwrap();
            trainer.take_answer(&mut fetching, Answer::Joined(None))?;
            let games: Vec<_> = ends.iter().copied().map(ended).collect();
            let page = Answer::Lichess {
                lines: games.len(),
                games,
                oldest_start: None,
            };
            trainer.take_answer(&mut fetching, page)
        })
        .unwrap();
        ends
    }

    async fn never_asked<T>() -> T {
        panic!("the site is asked")
    }

    #[test]
    fn a_run_asks_no_site_when_enough_games_are_kept() {
        let (trainer, account) = with_account(Site::Lichess);
        let selection = selection(&trainer);
        let ends = keep(&trainer, &account, 20);
        let found = find_without_check(&trainer, &account, &selection, never_asked());
        let found = block_on(found).unwrap();
        let taken: Vec<_> = found
            .games
            .iter()
            .map(|it| it.ended_at.as_second())
            .collect();
        assert_eq!((taken, found.failure), (ends, None));
    }

    #[test]
    fn a_run_adds_older_games_to_the_kept_ones_when_they_are_too_few() {
        let (trainer, account) = with_account(Site::Lichess);
        let selection = selection(&trainer);
        let mut ends = keep(&trainer, &account, 19);
        let asked = Cell::new(0);
        let get_games = |_| {
            asked.set(asked.get() + 1);
            ready(Ok(LichessAnswer {
                games: vec![ended(2), ended(1)],
                lines: 20,
                oldest_start: None,
            }))
        };
        let further = from_lichess(&trainer, &account, &selection, get_games);
        let found = block_on(find_without_check(&trainer, &account, &selection, further));
        ends.push(2);
        let games = found.unwrap().games;
        let taken: Vec<_> = games.iter().map(|it| it.ended_at.as_second()).collect();
        assert_eq!((taken, asked.get()), (ends, 1));
    }

    #[test]
    fn a_run_uses_kept_games_when_the_check_fails() {
        for count in [0, 5] {
            let (trainer, account) = with_account(Site::Lichess);
            let selection = selection(&trainer);
            let ends = if count > 0 {
                keep(&trainer, &account, count)
            } else {
                vec![]
            };
            let sites = Sites::default();
            let (run, judged) = run(&selection, |account| {
                let (trainer, sites, selection) = (&trainer, &sites, &selection);
                async move {
                    let check = ready(Err(Failed::Site(LookupFailure::NoConnection)));
                    let further = never_asked();
                    find_in_turn(trainer, sites, &account, selection, check, further).await
                }
            });
            let lookup = GameLookup {
                account,
                failure: Some(LookupFailure::NoConnection),
            };
            assert_eq!((run.lookups, judged), (vec![lookup], ends));
        }
    }

    #[test]
    fn a_run_within_10_minutes_of_a_check_uses_the_kept_games() {
        let (trainer, account) = with_account(Site::Lichess);
        let selection = selection(&trainer);
        keep(&trainer, &account, 20);
        // To ask a site through this fails.
        let nowhere = reqwest::Proxy::all("http://127.0.0.1:1").unwrap();
        let client = crate::accounts::client_builder("test")
            .proxy(nowhere)
            .build();
        let (client, sites) = (client.unwrap(), Sites::default());
        let found = find_games(&client, &trainer, &sites, &account, &selection);
        let found = block_on(found).unwrap();
        assert_eq!((found.games.len(), found.failure), (20, None));
    }

    #[test]
    fn a_run_can_be_cancelled_during_both_asks() {
        let (trainer, _) = with_account(Site::Lichess);
        let selection = selection(&trainer);
        for checks in [false, true] {
            let (sites, stop) = (Sites::default(), AtomicBool::new(false));
            let cancel = tokio::sync::Notify::new();
            let fetch = |account: Account| {
                let (trainer, sites, selection, cancel) = (&trainer, &sites, &selection, &cancel);
                async move {
                    let cancelled = async || {
                        cancel.notify_one();
                        pending::<()>().await;
                    };
                    let check = async {
                        if checks {
                            cancelled().await;
                        }
                        Ok(true)
                    };
                    let further = async {
                        cancelled().await;
                        Ok(Found::default())
                    };
                    find_in_turn(trainer, sites, &account, selection, check, further).await
                }
            };
            let judge = |_, _| never_asked();
            let running = go_through_accounts(&selection, cancel.notified(), &stop, fetch, judge);
            assert_eq!(block_on(running).unwrap().lookups, []);
            let next = sites.to(Site::Lichess).ask(Instant::now, ready(Ok(())));
            assert_eq!(block_on(next), Ok(()), "the turn goes on");
        }
    }

    /// How many games Lichess is asked for each time, and how many are found,
    /// when it answers with so many lines and so many games.
    fn ask_lichess(answers: &[(usize, i64)]) -> (Vec<usize>, usize) {
        let (trainer, account) = with_account(Site::Lichess);
        let asked = RefCell::new(vec![]);
        let get_games = |ask: LichessAsk| {
            let (lines, games) = answers[asked.borrow().len()];
            asked.borrow_mut().push(ask.most_games);
            let games = (1..=games).map(ended).collect();
            ready(Ok(LichessAnswer {
                games,
                lines,
                oldest_start: None,
            }))
        };
        let selection = selection(&trainer);
        let found = from_lichess(&trainer, &account, &selection, get_games);
        let found = block_on(found).unwrap();
        (asked.into_inner(), found.games.len())
    }

    #[test]
    fn lichess_is_asked_again_when_games_that_cannot_be_gone_through_fill_the_answer() {
        assert_eq!(ask_lichess(&[(20, 15), (25, 20)]), (vec![20, 25], 20));
    }

    #[test]
    fn lichess_is_asked_three_times_at_most() {
        let full = [(20, 0), (40, 0), (60, 0)];
        assert_eq!(ask_lichess(&full), (vec![20, 40, 60], 0));
    }

    #[test]
    fn lichess_is_asked_once_when_the_answer_is_short() {
        assert_eq!(ask_lichess(&[(7, 5)]), (vec![20], 5));
    }

    #[test]
    fn chess_com_months_are_kept_one_at_a_time() {
        let (trainer, account) = with_account(Site::ChessCom);
        let selection = selection(&trainer);
        let listed = months_before_2026(3);
        let get_month = |month: String| {
            ready(if month == listed[0] {
                Ok(vec![ended(middle_of(&month))])
            } else {
                Err(LookupFailure::NoConnection)
            })
        };
        let (run, judged) = run(&selection, |account| {
            let (trainer, selection, listed) = (&trainer, &selection, listed.clone());
            async move {
                let months = ready(Ok(listed));
                let further = from_chess_com(trainer, &account, selection, months, get_month);
                find_without_check(trainer, &account, selection, further).await
            }
        });
        let lookup = GameLookup {
            account: account.clone(),
            failure: Some(LookupFailure::NoConnection),
        };
        let kept = vec![middle_of(&listed[0])];
        assert_eq!((run.lookups, judged), (vec![lookup], kept));
        with_trainer(&trainer, |trainer| {
            assert_eq!(trainer.first_month(&account)?.as_deref(), Some(&*listed[2]));
            let kept = trainer.kept_to_go_through(&account, &selection)?;
            assert_eq!(kept, [ended(middle_of(&listed[0]))]);
            let next = trainer.next_month(&account, &selection, &listed, &[])?;
            assert_eq!(next.as_ref(), Some(&listed[1]));
            Ok(())
        })
        .unwrap();
    }

    #[test]
    fn the_run_tells_how_far_back_it_came_when_it_gives_up() {
        let (trainer, account) = with_account(Site::ChessCom);
        let selection = selection(&trainer);
        let asked = RefCell::new(vec![]);
        let get_month = |month: String| {
            let bullet = FetchedGame {
                speed: Speed::Bullet,
                ..ended(middle_of(&month))
            };
            asked.borrow_mut().push(month);
            ready(Ok(vec![bullet]))
        };
        let press = |listed: &[String]| {
            let (run, judged) = run(&selection, |account| {
                let months = ready(Ok(listed.to_vec()));
                let (trainer, selection) = (&trainer, &selection);
                async move {
                    let further = from_chess_com(trainer, &account, selection, months, get_month);
                    find_without_check(trainer, &account, selection, further).await
                }
            });
            assert_eq!((run.lookups[0].failure, judged), (None, vec![]));
            (run.limits, asked.take())
        };
        let listed = months_before_2026(30);
        let limit = Limit {
            account,
            month: listed[23].clone(),
        };
        assert_eq!(press(&listed), (vec![limit], listed[..24].to_vec()));
        assert_eq!(press(&listed), (vec![], listed[24..].to_vec()));

        // All there is takes just as many months as a run may fetch.
        with_trainer(&trainer, |trainer| {
            let account = selection.accounts[0].clone();
            trainer.remove_account(&account)?;
            trainer.add_account(&account)
        })
        .unwrap();
        let listed = &listed[..24];
        assert_eq!(press(listed), (vec![], listed.to_vec()));
    }

    #[test]
    fn nothing_is_asked_when_no_account_or_no_speed_is_ticked() {
        let (trainer, _) = with_account(Site::Lichess);
        let ticked = selection(&trainer);
        let no_account = Selection {
            accounts: vec![],
            ..ticked.clone()
        };
        let no_speed = Selection {
            speeds: vec![],
            ..ticked.clone()
        };
        for (selection, asks) in [(no_account, 0), (no_speed, 0), (ticked, 1)] {
            let asked = Cell::new(0);
            let (run, _) = run(&selection, |_| {
                asked.set(asked.get() + 1);
                ready(Ok(Found::default()))
            });
            assert_eq!((asked.get(), run.lookups.len()), (asks, asks));
        }
    }

    #[test]
    fn a_failure_of_the_trainer_is_not_one_of_the_site() {
        let (trainer, _) = with_account(Site::Lichess);
        let stop = AtomicBool::new(false);
        let fetch = |_| ready(Err(Failure::Progress));
        let judge = |_, _| ready(Ok(Judged::default()));
        let selection = selection(&trainer);
        let running = go_through_accounts(&selection, pending(), &stop, fetch, judge);
        assert!(matches!(block_on(running), Err(Failure::Progress)));

        let (sites, account) = (Sites::default(), &selection.accounts[0]);
        let check = ready(Err(Failed::Trainer(Failure::Progress)));
        let found = find_in_turn(&trainer, &sites, account, &selection, check, never_asked());
        assert!(matches!(block_on(found), Err(Failure::Progress)));
    }

    /// A run for two ticked Accounts where `judge` cancels, or gives up, during
    /// the first. Returns the run, whether `stop` is set, and the Accounts whose
    /// games were fetched.
    fn run_that_ends_early(is_cancelled: bool) -> (Run, bool, usize) {
        let (trainer, _) = with_account(Site::Lichess);
        let other = Account::new(Site::Lichess, "other").unwrap();
        with_trainer(&trainer, |trainer| trainer.add_account(&other)).unwrap();
        let selection = selection(&trainer);
        let stop = AtomicBool::new(false);
        let (cancel, fetches) = (tokio::sync::Notify::new(), Cell::new(0));
        let fetch = |_| {
            fetches.set(fetches.get() + 1);
            ready(Ok(Found::default()))
        };
        let judge = |_, _| {
            let (cancel, stop) = (&cancel, &stop);
            async move {
                if !is_cancelled {
                    return Ok(Judged {
                        games: 2,
                        turning_points: 5,
                        is_stopped: true,
                    });
                }
                cancel.notify_one();
                // Lets the run see the cancel while the Engine still judges.
                tokio::task::yield_now().await;
                let is_stopped = stop.load(Ordering::Relaxed);
                Ok(Judged {
                    games: 3,
                    turning_points: 0,
                    is_stopped,
                })
            }
        };
        let cancelled = cancel.notified();
        let running = go_through_accounts(&selection, cancelled, &stop, fetch, judge);
        let run = block_on(running).unwrap();
        (run, stop.load(Ordering::Relaxed), fetches.get())
    }

    #[test]
    fn a_cancel_while_judging_stops_the_engine_and_counts_its_games() {
        let (run, is_stopped, fetches) = run_that_ends_early(true);
        assert!(is_stopped);
        assert_eq!((run.games, run.lookups.len(), fetches), (3, 1, 1));
        assert!(!run.engine_failed);
    }

    #[test]
    fn a_run_ends_when_the_engine_gives_up() {
        let (run, is_stopped, fetches) = run_that_ends_early(false);
        assert!(!is_stopped);
        assert_eq!((run.games, run.lookups.len(), fetches), (2, 1, 1));
        assert_eq!(run.turning_points, 5, "what it found before is kept");
        assert!(run.engine_failed);
    }

    #[test]
    fn a_run_counts_the_turning_points_it_found() {
        let (trainer, _) = with_account(Site::Lichess);
        let other = Account::new(Site::Lichess, "other").unwrap();
        with_trainer(&trainer, |trainer| trainer.add_account(&other)).unwrap();
        let selection = selection(&trainer);
        let stop = AtomicBool::new(false);
        let fetch = |_| ready(Ok(Found::default()));
        let found = Cell::new(3);
        let judge = |_, _| {
            let turning_points = found.replace(4);
            ready(Ok(Judged {
                games: 1,
                turning_points,
                is_stopped: false,
            }))
        };
        let running = go_through_accounts(&selection, pending(), &stop, fetch, judge);
        let run = block_on(running).unwrap();
        assert_eq!((run.games, run.turning_points), (2, 7));
    }

    #[test]
    fn the_time_left_is_worked_out_from_the_games_that_are_done() {
        let minute = Duration::from_secs(60);
        assert_eq!(seconds_left(minute, 0, 20), None, "not before one is done");
        assert_eq!(seconds_left(minute, 1, 20), Some(19 * 60));
        assert_eq!(seconds_left(10 * minute, 10, 20), Some(600));
        assert_eq!(seconds_left(minute, 20, 20), Some(0));
    }

    /// What a run tells while the Engine goes through three games of an
    /// Account and is told twice how far each has come.
    fn steps_of_three_games() -> Vec<Step> {
        let games: Vec<_> = (1..=3).map(ended).collect();
        let told = RefCell::new(vec![]);
        let find = |_: &FetchedGame, reached: &mut dyn FnMut(usize, usize)| {
            reached(1, 4);
            reached(3, 4);
            Ok(vec![])
        };
        let save = |_: &FetchedGame, _: &[TurningPoint]| Ok(0);
        go_through(&games, find, save, |step| told.borrow_mut().push(step)).unwrap();
        told.into_inner()
    }

    #[test]
    fn a_run_tells_how_far_it_is_within_a_game() {
        let told = steps_of_three_games();
        let within: Vec<_> = told.iter().map(|at| (at.game, at.step, at.steps)).collect();
        let game = |game| [(game, 0, 0), (game, 1, 4), (game, 3, 4)];
        assert_eq!(within, [game(1), game(2), game(3)].concat());
    }

    #[test]
    fn the_time_left_starts_over_for_the_next_account() {
        // The games of each Account are gone through by themselves.
        for _account in 0..2 {
            let told = steps_of_three_games();
            let (first, later) = told.split_at(3);
            assert!(first.iter().all(|at| at.seconds_left.is_none()));
            assert!(later.iter().all(|at| at.seconds_left.is_some()));
            // The same through a game: worked out within one, it would grow.
            assert_eq!(later[0].seconds_left, later[2].seconds_left);
        }
    }

    #[test]
    fn the_newest_game_is_gone_through_first() {
        let (trainer, _) = with_account(Site::Lichess);
        let selection = selection(&trainer);
        let (run, judged) = run(&selection, |account| {
            let (trainer, selection) = (&trainer, &selection);
            let get_games = |_| {
                let games = [20, 40, 10, 30];
                let games = games.into_iter().map(ended).collect();
                ready(Ok(LichessAnswer {
                    games,
                    lines: 4,
                    oldest_start: None,
                }))
            };
            async move {
                let further = from_lichess(trainer, &account, selection, get_games);
                find_without_check(trainer, &account, selection, further).await
            }
        });
        assert_eq!((run.games, judged), (4, vec![40, 30, 20, 10]));
    }

    #[test]
    fn a_game_that_is_stopped_is_not_stored_but_those_before_it_are() {
        let games: Vec<_> = (1..=3).map(ended).collect();
        let go_through = |stops_at: usize| {
            let (stored, reported) = (RefCell::new(vec![]), RefCell::new(vec![]));
            let mut asked = 0;
            let find = |_: &FetchedGame, _: &mut dyn FnMut(usize, usize)| {
                asked += 1;
                if asked == stops_at {
                    Err(Stopped)
                } else {
                    Ok(vec![])
                }
            };
            let save = |game: &FetchedGame, _: &[TurningPoint]| {
                stored.borrow_mut().push(game.ended_at.as_second());
                // Two of its Turning Points are shown.
                Ok(2)
            };
            let report = |at: Step| reported.borrow_mut().push(at.game);
            let done = go_through(&games, find, save, report).unwrap();
            let done = (done.games, done.turning_points, done.is_stopped);
            (done, stored.into_inner(), reported.into_inner())
        };
        assert_eq!(go_through(2), ((1, 2, true), vec![1], vec![1, 2]));
        assert_eq!(go_through(1), ((0, 0, true), vec![], vec![1]));
        assert_eq!(go_through(4), ((3, 6, false), vec![1, 2, 3], vec![1, 2, 3]));
    }

    #[test]
    fn the_engine_is_asked_as_the_trainer_wants_until_it_is_stopped() {
        let stop = AtomicBool::new(false);
        let asked = RefCell::new(vec![]);
        let ask = |position: &str, nodes, lines| {
            asked.borrow_mut().push((position.to_owned(), nodes, lines));
            if position == "broken" {
                return Err(io::Error::other("it stopped"));
            }
            Ok(vec![
                Line {
                    score: engine::Score::Mate(-2),
                    moves: vec!["e2e4".into()],
                },
                Line {
                    score: engine::Score::Pawns(-30),
                    moves: vec!["d2d4".into(), "d7d5".into()],
                },
            ])
        };
        let told = RefCell::new(vec![]);
        let reached = |step, steps| told.borrow_mut().push((step, steps));
        let mut judge = EngineJudge {
            ask,
            stop: &stop,
            reached,
        };
        judge.reached(3, 80);
        assert_eq!(*told.borrow(), [(3, 80)]);
        let lines = [
            JudgedLine {
                score: Score::Mate(-2),
                moves: vec!["e2e4".into()],
            },
            JudgedLine {
                score: Score::Pawns(-30),
                moves: vec!["d2d4".into(), "d7d5".into()],
            },
        ];
        assert_eq!(judge.judge("careful", Care::Careful).unwrap(), lines);
        assert_eq!(judge.judge("quick", Care::Quick).unwrap(), lines);
        assert_eq!(judge.judge("broken", Care::Quick), Err(Stopped));
        stop.store(true, Ordering::Relaxed);
        assert_eq!(judge.judge("cancelled", Care::Quick), Err(Stopped));
        let (quick, careful) = (Care::Quick, Care::Careful);
        let expected = [
            ("careful".to_owned(), careful.nodes(), careful.lines()),
            ("quick".to_owned(), quick.nodes(), quick.lines()),
            ("broken".to_owned(), quick.nodes(), quick.lines()),
        ];
        assert_eq!(*asked.borrow(), expected, "not asked when it is stopped");
        assert_ne!(expected[0].1, expected[1].1);
    }

    #[test]
    fn the_ui_gets_the_names_it_knows() {
        let account = Account::new(Site::ChessCom, "someone").unwrap();
        let progress = Progress {
            account: account.clone(),
            game: 7,
            games: 20,
            step: 3,
            steps: 80,
            seconds_left: Some(300),
        };
        assert_eq!(
            serde_json::to_string(&progress).unwrap(),
            r#"{"account":{"site":"chess-com","username":"someone"},"game":7,"games":20,"step":3,"steps":80,"secondsLeft":300}"#
        );
        let unknown = Progress {
            seconds_left: None,
            ..progress
        };
        let unknown = serde_json::to_value(&unknown).unwrap();
        assert_eq!(unknown["secondsLeft"], json!(null));
        let run = Run {
            lookups: vec![GameLookup {
                account: account.clone(),
                failure: Some(LookupFailure::TooManyRequests),
            }],
            limits: vec![Limit {
                account,
                month: "2024-02".into(),
            }],
            engine_failed: false,
            games: 3,
            turning_points: 5,
        };
        assert_eq!(
            serde_json::to_string(&run).unwrap(),
            r#"{"lookups":[{"account":{"site":"chess-com","username":"someone"},"failure":"tooManyRequests"}],"limits":[{"account":{"site":"chess-com","username":"someone"},"month":"2024-02"}],"engineFailed":false,"games":3,"turningPoints":5}"#
        );
    }

    #[test]
    fn a_selection_has_the_names_the_ui_sends_and_gets() {
        for sent in [
            r#"{"accounts":[{"site":"lichess","username":"someone"},{"site":"chess-com","username":"other"}],"speeds":["bullet","blitz","rapid","classical","daily"],"fromMonth":"2024-03","toMonth":"2025-01"}"#,
            r#"{"accounts":[],"speeds":[],"fromMonth":null,"toMonth":null}"#,
        ] {
            let read: Selection = serde_json::from_str(sent).unwrap();
            assert_eq!(serde_json::to_string(&read).unwrap(), sent);
        }
        for speed in Speed::ALL {
            assert_eq!(serde_json::to_value(speed).unwrap(), json!(speed.name()));
            assert_eq!(Speed::from_name(speed.name()), Some(speed));
        }

        let (trainer, _) = with_account(Site::Lichess);
        let screen = with_trainer(&trainer, |trainer| trainer.turning_points()).unwrap();
        let screen = serde_json::to_value(screen).unwrap();
        for name in ["selection", "firstMonth", "thisMonth"] {
            assert!(screen.get(name).is_some(), "{name}");
        }
    }

    /// The Turning Point of a game where Black allowed mate on f7 and g6 was
    /// the move.
    fn mate_allowed() -> TurningPoint {
        TurningPoint {
            move_number: 3,
            start: "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 2 3".into(),
            opponent_move: Some("d1h5".into()),
            played: "g8f6".into(),
            best_line: vec!["g7g6".into(), "h5f3".into(), "g8f6".into()],
            answer_line: vec!["h5f7".into()],
            chance_before: 47,
            chance_after: 0,
            score_before: Some(Score::Pawns(-30)),
            score_after: Some(Score::Mate(-1)),
            missed: false,
            gain: Some(Gain::MateInOne),
            exercise: Some(ExerciseKind::Answer),
        }
    }

    /// Where these moves lead from a Turning Point, and what is left for the
    /// Engine.
    fn explore(point: TurningPoint, moves: &[&str]) -> (Explored, Option<Unjudged>) {
        let mut trainer = Trainer::open(Environment {
            clock: Box::new(jiff::Zoned::now),
            seed: 1,
            database: ":memory:".into(),
        })
        .unwrap();
        let account = Account::new(Site::Lichess, "someone").unwrap();
        trainer.add_account(&account).unwrap();
        let ended_at = Timestamp::from_second(0).unwrap();
        trainer
            .save_gone_through(&account, ended_at, Speed::Blitz, &[point])
            .unwrap();
        let id = trainer.turning_points().unwrap().turning_points[0].id;
        let moves: Vec<_> = moves.iter().map(|&uci| uci.to_owned()).collect();
        trainer.explore_turning_point(id, &moves).unwrap().unwrap()
    }

    #[test]
    fn the_ui_gets_what_a_move_tried_leads_to_by_the_names_it_knows() {
        let mut stored = serde_json::to_value(explore(mate_allowed(), &[]).0).unwrap();
        let legal = stored["legalMoves"].take();
        let legal = legal.as_array().unwrap();
        assert!(legal.contains(&json!({"from": "g8", "to": "f6"})));
        let expected = json!({
            "steps": [],
            "turn": "black",
            "legalMoves": null,
            "ended": false,
            "white": 53,
            "score": {"pawns": 30},
            "next": {
                "move": {"san": "g6", "from": "g7", "to": "g6", "explanation": ""},
                "uci": "g7g6",
            },
            "verdict": null,
            "judging": "stored",
        });
        assert_eq!(stored, expected);

        let played = serde_json::to_value(explore(mate_allowed(), &["g8f6"]).0).unwrap();
        let step = &played["steps"][0];
        assert_eq!(
            (&step["move"]["san"], &step["uci"]),
            (&json!("Nf6"), &json!("g8f6"))
        );
        assert_eq!(step["position"]["lastMove"], step["move"]);
        assert_eq!(played["verdict"], "played");
        assert_eq!(played["score"], json!({"mate": 1}));

        // A Turning Point that was stored before the scores were kept.
        let unscored = TurningPoint {
            score_before: None,
            score_after: None,
            ..mate_allowed()
        };
        let unscored = serde_json::to_value(explore(unscored, &[]).0).unwrap();
        assert_eq!(
            (&unscored["white"], &unscored["score"]),
            (&json!(53), &json!(null))
        );

        // Qe7 is in neither stored line.
        let (explored, unjudged) = explore(mate_allowed(), &["d8e7"]);
        let judging = |explored: &Explored| {
            let explored = serde_json::to_value(explored).unwrap();
            (explored["judging"].clone(), explored["score"].clone())
        };
        assert_eq!(judging(&explored), (json!("no-engine"), json!(null)));
        let busy = Explored {
            judging: Judging::Busy,
            ..explored.clone()
        };
        assert_eq!(judging(&busy), (json!("busy"), json!(null)));
        let lines = [JudgedLine {
            score: Score::Pawns(40),
            moves: vec!["g1f3".into()],
        }];
        let judged = explored.judged(&unjudged.unwrap(), &lines);
        let judged = serde_json::to_value(judged).unwrap();
        assert_eq!(
            (&judged["judging"], &judged["verdict"]),
            (&json!("engine"), &json!("holds"))
        );
        assert_eq!(judged["score"], json!({"pawns": 40}));
    }

    #[test]
    fn a_position_is_not_judged_when_the_engine_is_not_there_or_does_not_start() {
        let position = "r1b1kbnr/ppppqppp/2n5/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4";
        let kept = KeptEngine::default();
        assert_eq!(
            judge_one(&kept, None, position, Care::Careful),
            Err(Judging::NoEngine)
        );
        let folder = tempfile::tempdir().unwrap();
        let no_program = folder.path().join("stockfish");
        assert_eq!(
            judge_one(&kept, Some(&no_program), position, Care::Careful),
            Err(Judging::Busy)
        );
    }

    /// Run it by hand:
    /// `STOCKFISH=/path/to/stockfish cargo test -p chess-trainer -- --ignored stockfish_`.
    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_finds_the_turning_point_in_a_game() {
        let program = std::env::var("STOCKFISH").expect("STOCKFISH names the program");
        let mut engine = Engine::start(Path::new(&program), 1).unwrap();
        let stop = AtomicBool::new(false);
        let mated = |side| game(side, "e4 e5 Bc4 Nc6 Qh5 Nf6 Qxf7#", 0);

        // With another number of threads than it was started with.
        let mut told = vec![];
        let mut reached = |step, steps| told.push((step, steps));
        let found = find(&mut engine, &stop, &mated(Side::Black), 2, &mut reached).unwrap();
        assert_eq!((told[0], told.last()), ((0, 16), Some(&(14, 16))));
        let [point] = &found[..] else {
            panic!("{found:?}");
        };
        assert_eq!((point.move_number, point.played.as_str()), (3, "g8f6"));
        assert!(!point.missed);
        assert_eq!(point.gain, Some(Gain::MateInOne));
        assert_eq!(point.exercise, Some(ExerciseKind::Answer));
        assert_eq!(point.answer_line[0], "h5f7");
        // Both for Black, who is mated in one after the move.
        assert!(matches!(point.score_before, Some(Score::Pawns(_))));
        assert_eq!(point.score_after, Some(Score::Mate(-1)));

        let mut find = |side| find(&mut engine, &stop, &mated(side), 1, &mut |_, _| {});
        assert_eq!(find(Side::White), Ok(vec![]));
        stop.store(true, Ordering::Relaxed);
        assert_eq!(find(Side::Black), Err(Stopped));
    }

    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_judges_a_move_tried_off_the_stored_lines() {
        let program = std::env::var("STOCKFISH").expect("STOCKFISH names the program");
        // Qe7 defends f7 too.
        let (explored, unjudged) = explore(mate_allowed(), &["d8e7"]);
        let unjudged = unjudged.unwrap();
        let kept = KeptEngine::default();
        let lines = judge_one(
            &kept,
            Some(Path::new(&program)),
            &unjudged.position(),
            Care::Careful,
        )
        .unwrap();
        let explored = explored.judged(&unjudged, &lines);
        assert_eq!(explored.judging, Judging::Engine);
        assert!(matches!(explored.white, Some(30..=70)), "{explored:?}");
        assert!(
            matches!(explored.score, Some(Score::Pawns(_))),
            "{explored:?}"
        );
        assert_eq!(explored.verdict, Some(Verdict::Holds));
        assert!(explored.next.is_some());
    }

    /// A run for every Account in the Selection, with the real sites and no
    /// Engine: each game is stored as gone through with no Turning Points. It
    /// migrates and writes the database, so run it on a COPY:
    /// `PROGRESS=/path/to/copy.sqlite cargo test -p chess-trainer -- --ignored --nocapture real_sites`.
    /// It presses twice. With `SPEEDS=blitz,rapid` (and `FROM=2025-01`,
    /// `TO=2025-06`) it changes the Selection first and presses once.
    #[test]
    #[ignore = "needs a database and asks the sites on the network"]
    fn a_run_against_the_real_sites() {
        let var = |name| std::env::var(name).ok();
        let database = var("PROGRESS").expect("PROGRESS names a copy of a database");
        let mut trainer = Trainer::open(Environment {
            clock: Box::new(jiff::Zoned::now),
            seed: 1,
            database: database.into(),
        })
        .unwrap();
        let mut chosen = trainer.selection().unwrap();
        let mut presses = 2;
        if let Some(speeds) = var("SPEEDS") {
            let speeds = speeds
                .split(',')
                .map(|name| Speed::from_name(name).unwrap());
            chosen.speeds = speeds.collect();
            (chosen.from_month, chosen.to_month) = (var("FROM"), var("TO"));
            assert!(trainer.set_selection(&chosen).unwrap());
            presses = 1;
        }
        let shown = |trainer: &Mutex<Result<Trainer, Failure>>| {
            let screen = with_trainer(trainer, |trainer| trainer.turning_points()).unwrap();
            println!(
                "shown: {} games, {:?} to {:?}, {} Turning Points, first month {:?}",
                screen.games,
                screen.first_day,
                screen.last_day,
                screen.turning_points.len(),
                screen.first_month,
            );
        };
        let trainer = Mutex::new(Ok(trainer));
        println!(
            "Selection: {} Accounts, {:?}, {:?} to {:?}",
            chosen.accounts.len(),
            chosen.speeds,
            chosen.from_month,
            chosen.to_month,
        );
        shown(&trainer);
        let client = crate::accounts::client_builder("test").build().unwrap();
        let sites = Sites::default();
        for press in 1..=presses {
            println!("press {press}");
            let fetch = |account: Account| {
                let (client, trainer, sites, chosen) = (&client, &trainer, &sites, &chosen);
                async move { find_games(client, trainer, sites, &account, chosen).await }
            };
            let judge = |account: Account, games: Vec<FetchedGame>| {
                let describe = |game: Option<&FetchedGame>| {
                    game.map(|game| {
                        let day = game.ended_at.to_zoned(TimeZone::system()).date();
                        format!("{:?} {day}", game.speed)
                    })
                };
                println!(
                    "{:?}: takes {} games, newest {:?}, oldest {:?}",
                    account.site(),
                    games.len(),
                    describe(games.first()),
                    describe(games.last()),
                );
                let save = |game: &FetchedGame, found: &[TurningPoint]| {
                    with_trainer(&trainer, |trainer| {
                        trainer.save_gone_through(&account, game.ended_at, game.speed, found)?;
                        trainer.shown(found)
                    })
                };
                ready(go_through(&games, |_, _| Ok(vec![]), save, |_| {}))
            };
            let stop = AtomicBool::new(false);
            let running = go_through_accounts(&chosen, pending(), &stop, fetch, judge);
            let run = block_on(running).unwrap();
            for lookup in &run.lookups {
                let site = lookup.account.site();
                println!("{site:?}: failure {:?}", lookup.failure);
            }
            for limit in &run.limits {
                let site = limit.account.site();
                println!("{site:?}: gave up at {}", limit.month);
            }
            shown(&trainer);
        }
    }
}
