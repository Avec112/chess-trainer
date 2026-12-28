//! Goes through the newest games of the player's Accounts when they ask for it:
//! the Engine judges them, and the Trainer keeps the Turning Points it finds.
//! The games are thrown away afterwards.

use std::{
    io,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::Instant,
};

use jiff::Timestamp;
use reqwest::Client;
use serde::Serialize;
use tauri::{AppHandle, Manager, State, async_runtime::spawn_blocking, ipc::Channel};
use tokio::{pin, select, sync::Notify};
use trainer::{
    Account, Care, Explored, Judge, JudgedLine, Judging, LichessAsk, Score, Site, Speed, Stopped,
    TurningPoint, TurningPointsScreen,
};

use crate::{
    Failure, SharedTrainer,
    accounts::LookupFailure,
    chess_com,
    engine::{self, Engine, Line},
    games::{self, GameLookup, PlayedGame},
    logged_failure,
    sites::Sites,
    stockfish::{self, EngineUse},
    with_trainer,
};

/// The most games of an Account to go through at a time.
const MOST_GAMES: usize = 20;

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
}

/// How it went. What was done before it ended is kept.
#[derive(Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Run {
    /// The Accounts that were reached before the end.
    lookups: Vec<GameLookup>,
    /// The Engine is not fetched, did not start, or gave up.
    engine_failed: bool,
    /// The games that were gone through.
    games: usize,
}

#[tauri::command]
pub fn turning_points(trainer: SharedTrainer) -> Result<TurningPointsScreen, Failure> {
    with_trainer(&trainer, |trainer| trainer.turning_points())
}

/// Fetches the newest games of every Account that are not gone through, and
/// lets the Engine judge them, one at a time. Ends early if the player cancels
/// or the Engine gives up.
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
    // Before any site is asked: its answer is of no use without the Engine.
    let Some(engine) = start_engine(&app).await? else {
        return Ok(Run {
            engine_failed: true,
            ..Run::default()
        });
    };
    let mut engine = Some(engine);
    let cancel = &running.cancel;
    let run = go_through_accounts(&app, &trainer, &sites, cancel, &on_progress, &mut engine).await;
    // Quitting can take a second, which a thread like this one must not wait
    // for. It has quit before `running` lets the Engine be removed.
    let _ = spawn_blocking(move || drop(engine)).await;
    run
}

/// Goes through the games of one Account at a time. The Engine is taken out of
/// `engine` while it judges, and is back there between the Accounts.
async fn go_through_accounts(
    app: &AppHandle,
    trainer: &SharedTrainer<'_>,
    sites: &Sites,
    cancel: &Notify,
    on_progress: &Channel<Progress>,
    engine: &mut Option<Engine>,
) -> Result<Run, Failure> {
    let mut run = Run::default();
    let mut accounts = with_trainer(trainer, |trainer| trainer.accounts())?;
    accounts.retain(|account| SITES.contains(&account.site()));
    let client = games::client(app)?;
    let stop = Arc::new(AtomicBool::new(false));
    let cancelled = cancel.notified();
    pin!(cancelled);
    for account in accounts {
        let report = {
            let (on_progress, account) = (on_progress.clone(), account.clone());
            move |game, games| {
                let account = account.clone();
                // It goes on even if its progress cannot be shown.
                let _ = on_progress.send(Progress {
                    account,
                    game,
                    games,
                });
            }
        };
        report(0, 0);
        let after = with_trainer(trainer, |trainer| trainer.games_gone_through_to(&account))?;
        let fetch = fetch_newest(&client, &account, after);
        let games = select! {
            biased;
            () = &mut cancelled => break,
            games = sites.to(account.site()).ask(Instant::now, fetch) => games,
        };
        let games = match games {
            Ok(games) => games,
            Err(failure) => {
                let failure = Some(failure);
                run.lookups.push(GameLookup { account, failure });
                continue;
            }
        };
        // The Engine thinks on a thread of its own. The Trainer is only locked
        // there while a game is stored.
        let judging = spawn_blocking({
            let (app, stop, account) = (app.clone(), stop.clone(), account.clone());
            let mut engine = engine.take().expect("the engine is back between accounts");
            move || {
                let trainer: SharedTrainer = app.state();
                let save = |ended_at, found: &[TurningPoint]| {
                    with_trainer(&trainer, |trainer| {
                        trainer.save_gone_through(&account, ended_at, Speed::Blitz, found)
                    })
                };
                let find = |game: &PlayedGame| find(&mut engine, &stop, game);
                let done = go_through(&games, find, save, |game| report(game, games.len()));
                (engine, done)
            }
        });
        pin!(judging);
        let judged = select! {
            biased;
            () = &mut cancelled => {
                stop.store(true, Ordering::Relaxed);
                judging.await
            }
            judged = &mut judging => judged,
        };
        let (returned, done) = judged.map_err(logged_failure)?;
        *engine = Some(returned);
        let (done, is_stopped) = done?;
        run.games += done;
        run.lookups.push(GameLookup {
            account,
            failure: None,
        });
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
/// Point, or a move is not legal.
#[tauri::command]
pub async fn explore_turning_point(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    engine_use: State<'_, EngineUse>,
    id: i64,
    moves: Vec<String>,
) -> Result<Option<Explored>, Failure> {
    let explored = with_trainer(&trainer, |trainer| {
        trainer.explore_turning_point(id, &moves)
    })?;
    let (explored, unjudged) = match explored {
        Some((explored, Some(unjudged))) => (explored, unjudged),
        known => return Ok(known.map(|(explored, _)| explored)),
    };
    let judged = match engine_use.0.start() {
        None => Err(Judging::Busy),
        Some(_running) => {
            let program = stockfish::installed(&stockfish::folder(&app)?);
            let position = unjudged.position();
            // The Engine thinks on a thread of its own, and has quit there
            // before `_running` lets it be removed.
            let judging = spawn_blocking(move || judge_once(program.as_deref(), &position));
            judging.await.map_err(logged_failure)?
        }
    };
    Ok(Some(match judged {
        Ok(lines) => explored.judged(&unjudged, &lines),
        Err(judging) => Explored {
            judging,
            ..explored
        },
    }))
}

/// A careful judgement of one position, by an Engine that is started for it
/// and has quit when this returns. Otherwise why there is none: the Engine is
/// not on the computer, or it does not start or answer.
// shortcut: the Engine is started for every move tried, about half a second; keep one running while the page is open if that feels slow
fn judge_once(program: Option<&Path>, position: &str) -> Result<Vec<JudgedLine>, Judging> {
    let program = program.ok_or(Judging::NoEngine)?;
    let mut engine = Engine::start(program).map_err(|error| {
        eprintln!("could not start the engine: {error}");
        Judging::Busy
    })?;
    let stop = AtomicBool::new(false);
    let ask = |position: &str, nodes, lines| engine.judge(position, nodes, lines);
    let judged = EngineJudge { ask, stop: &stop }.judge(position, Care::Careful);
    judged.map_err(|Stopped| Judging::Busy)
}

/// `None` if the Engine is not fetched, or does not start.
async fn start_engine(app: &AppHandle) -> Result<Option<Engine>, Failure> {
    let Some(program) = stockfish::installed(&stockfish::folder(app)?) else {
        return Ok(None);
    };
    let started = spawn_blocking(move || Engine::start(&program));
    let started = started.await.map_err(logged_failure)?;
    Ok(started
        .inspect_err(|error| eprintln!("could not start the engine: {error}"))
        .ok())
}

/// The games of an Account to go through, each with the time it ended.
async fn fetch_newest(
    client: &Client,
    account: &Account,
    after: Option<Timestamp>,
) -> Result<Vec<(Timestamp, PlayedGame)>, LookupFailure> {
    let games = match account.site() {
        Site::Lichess => {
            let ask = LichessAsk {
                speeds: vec![Speed::Blitz, Speed::Rapid],
                // One that started after another ended also ended after it.
                since: after
                    .and_then(|at| Timestamp::from_millisecond(at.as_millisecond() + 1).ok()),
                until: None,
                most_games: MOST_GAMES,
            };
            let answer = games::fetch_from_lichess(client, account, &ask, |_| {}).await;
            answer.and_then(games::with_games)
        }
        Site::ChessCom => {
            // Older months have no newer games than one that is not new. Three
            // months are enough however few games they have.
            let has_newest = |months, games: &[PlayedGame]| {
                // `None` is before every time.
                let newer = games.iter().filter(|game| game.ended_at > after).count();
                let reaches_back =
                    |game: &PlayedGame| game.ended_at.is_some() && game.ended_at <= after;
                months >= 3 || newer >= MOST_GAMES || games.iter().any(reaches_back)
            };
            chess_com::fetch(client, account, has_newest, |_| {}).await
        }
    };
    to_go_through(games, after)
}

/// The games to go through among those a site answered with. That it has none
/// is a failure only the first time: later, nothing is new.
fn to_go_through(
    games: Result<Vec<PlayedGame>, LookupFailure>,
    after: Option<Timestamp>,
) -> Result<Vec<(Timestamp, PlayedGame)>, LookupFailure> {
    match games {
        Err(LookupFailure::NoGames) if after.is_some() => Ok(vec![]),
        games => Ok(newest(games?, after)),
    }
}

/// The last `MOST_GAMES` that ended after `after`, the oldest first, so that
/// the newer ones are left for the next time if the player cancels.
fn newest(games: Vec<PlayedGame>, after: Option<Timestamp>) -> Vec<(Timestamp, PlayedGame)> {
    let ended_after =
        |game: PlayedGame| Some((game.ended_at.filter(|&at| Some(at) > after)?, game));
    let mut games: Vec<_> = games.into_iter().filter_map(ended_after).collect();
    games.sort_by_key(|&(ended_at, _)| ended_at);
    games.split_off(games.len().saturating_sub(MOST_GAMES))
}

/// Finds the Turning Points in one game at a time and stores them before the
/// next, so that the games that are done are kept whatever happens then.
/// Returns how many were done, and whether it stopped before the last.
fn go_through(
    games: &[(Timestamp, PlayedGame)],
    mut find: impl FnMut(&PlayedGame) -> Result<Vec<TurningPoint>, Stopped>,
    save: impl Fn(Timestamp, &[TurningPoint]) -> Result<(), Failure>,
    report: impl Fn(usize),
) -> Result<(usize, bool), Failure> {
    for (done, (ended_at, game)) in games.iter().enumerate() {
        report(done + 1);
        let Ok(found) = find(game) else {
            return Ok((done, true));
        };
        save(*ended_at, &found)?;
    }
    Ok((games.len(), false))
}

/// The Turning Points in a game, as the Engine judges it.
fn find(
    engine: &mut Engine,
    stop: &AtomicBool,
    game: &PlayedGame,
) -> Result<Vec<TurningPoint>, Stopped> {
    engine.new_game().map_err(gave_up)?;
    let ask = |position: &str, nodes, lines| engine.judge(position, nodes, lines);
    trainer::turning_points(&game.as_game(), &mut EngineJudge { ask, stop })
}

/// The Engine as the Trainer asks it, until `stop` is set. The Engine cannot be
/// stopped while it judges a position, which takes less than a second.
struct EngineJudge<'a, A> {
    /// Judges a position with so many positions searched and lines returned.
    ask: A,
    stop: &'a AtomicBool,
}

impl<A: FnMut(&str, u32, u32) -> io::Result<Vec<Line>>> Judge for EngineJudge<'_, A> {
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
    use std::{cell::RefCell, path::Path};

    use serde_json::json;
    use trainer::{Environment, ExerciseKind, Gain, GameResult, Side, Trainer, Unjudged, Verdict};

    use super::*;

    fn game(side: Side, moves: &str, ended_at: Option<i64>) -> PlayedGame {
        PlayedGame {
            side,
            moves: moves.into(),
            opening: None,
            result: GameResult::Lost,
            speed: Speed::Blitz,
            ended_at: ended_at.map(|at| Timestamp::from_second(at).unwrap()),
        }
    }

    fn ended(at: Option<i64>) -> PlayedGame {
        game(Side::White, "e4 e5", at)
    }

    #[test]
    fn the_newest_games_that_are_not_gone_through_come_oldest_first() {
        let newest = |times: &[Option<i64>], after: Option<i64>| -> Vec<i64> {
            let games = times.iter().map(|&at| ended(at)).collect();
            let after = after.map(|after| Timestamp::from_second(after).unwrap());
            let newest = newest(games, after);
            newest.iter().map(|(at, _)| at.as_second()).collect()
        };
        let times = [Some(30), None, Some(10), Some(20), Some(40)];
        assert_eq!(newest(&times, Some(20)), [30, 40]);
        assert_eq!(newest(&times, Some(40)), [0; 0]);
        assert_eq!(newest(&times, None), [10, 20, 30, 40]);
        let many: Vec<_> = (1..=25).rev().map(Some).collect();
        assert_eq!(newest(&many, None), (6..=25).collect::<Vec<_>>());
        assert_eq!(newest(&many, Some(3)), (6..=25).collect::<Vec<_>>());
        assert_eq!(newest(&many, Some(23)), [24, 25]);
    }

    #[test]
    fn no_games_is_a_failure_only_before_any_is_gone_through() {
        let earlier = Some(Timestamp::from_second(10).unwrap());
        let failed = |failure, after| to_go_through(Err(failure), after);
        let no_games = LookupFailure::NoGames;
        assert_eq!(failed(no_games, earlier), Ok(vec![]));
        assert_eq!(failed(no_games, None), Err(no_games));
        // Any other failure is one both times.
        let no_connection = LookupFailure::NoConnection;
        assert_eq!(failed(no_connection, earlier), Err(no_connection));
    }

    #[test]
    fn a_game_that_is_stopped_is_not_stored_but_those_before_it_are() {
        let games = newest((1..=3).map(|at| ended(Some(at))).collect(), None);
        let go_through = |stops_at: usize| {
            let (stored, reported) = (RefCell::new(vec![]), RefCell::new(vec![]));
            let mut asked = 0;
            let find = |_: &PlayedGame| {
                asked += 1;
                if asked == stops_at {
                    Err(Stopped)
                } else {
                    Ok(vec![])
                }
            };
            let save = |ended_at: Timestamp, _: &[TurningPoint]| {
                stored.borrow_mut().push(ended_at.as_second());
                Ok(())
            };
            let report = |game| reported.borrow_mut().push(game);
            let done = go_through(&games, find, save, report).unwrap();
            (done, stored.into_inner(), reported.into_inner())
        };
        assert_eq!(go_through(2), ((1, true), vec![1], vec![1, 2]));
        assert_eq!(go_through(1), ((0, true), vec![], vec![1]));
        assert_eq!(go_through(4), ((3, false), vec![1, 2, 3], vec![1, 2, 3]));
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
        let mut judge = EngineJudge { ask, stop: &stop };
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
        };
        assert_eq!(
            serde_json::to_string(&progress).unwrap(),
            r#"{"account":{"site":"chess-com","username":"someone"},"game":7,"games":20}"#
        );
        let run = Run {
            lookups: vec![GameLookup {
                account,
                failure: Some(LookupFailure::TooManyRequests),
            }],
            engine_failed: false,
            games: 3,
        };
        assert_eq!(
            serde_json::to_string(&run).unwrap(),
            r#"{"lookups":[{"account":{"site":"chess-com","username":"someone"},"failure":"tooManyRequests"}],"engineFailed":false,"games":3}"#
        );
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
        assert_eq!(judge_once(None, position), Err(Judging::NoEngine));
        let folder = tempfile::tempdir().unwrap();
        let no_program = folder.path().join("stockfish");
        assert_eq!(judge_once(Some(&no_program), position), Err(Judging::Busy));
    }

    /// Run it by hand:
    /// `STOCKFISH=/path/to/stockfish cargo test -p chess-trainer -- --ignored stockfish_`.
    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_finds_the_turning_point_in_a_game() {
        let program = std::env::var("STOCKFISH").expect("STOCKFISH names the program");
        let mut engine = Engine::start(Path::new(&program)).unwrap();
        let stop = AtomicBool::new(false);
        let mated = |side| game(side, "e4 e5 Bc4 Nc6 Qh5 Nf6 Qxf7#", None);

        let found = find(&mut engine, &stop, &mated(Side::Black)).unwrap();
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

        assert_eq!(find(&mut engine, &stop, &mated(Side::White)), Ok(vec![]));
        stop.store(true, Ordering::Relaxed);
        assert_eq!(find(&mut engine, &stop, &mated(Side::Black)), Err(Stopped));
    }

    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_judges_a_move_tried_off_the_stored_lines() {
        let program = std::env::var("STOCKFISH").expect("STOCKFISH names the program");
        // Qe7 defends f7 too.
        let (explored, unjudged) = explore(mate_allowed(), &["d8e7"]);
        let unjudged = unjudged.unwrap();
        let lines = judge_once(Some(Path::new(&program)), &unjudged.position()).unwrap();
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
}
