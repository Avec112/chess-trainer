//! Talks to the Engine through the UCI protocol. The Engine is a program of its
//! own that the app starts (ADR 0005).

use std::{
    io::{self, BufRead, BufReader, Write},
    path::Path,
    process::{Child, ChildStdin, Command, Stdio},
    sync::{
        Mutex, MutexGuard, PoisonError,
        mpsc::{self, Receiver, RecvTimeoutError},
    },
    thread,
    time::{Duration, Instant},
};

/// How long the Engine may take to answer. It judges a position in a second
/// or so.
const TIME_LIMIT: Duration = Duration::from_secs(30);

/// How long the Engine gets to stop by itself.
const QUIT_LIMIT: Duration = Duration::from_secs(1);

/// Before there was a choice, the Engine got half the threads, up to this many.
const MOST_THREADS: usize = 4;

/// The numbers of threads the player chooses between.
const STEPS: [usize; 4] = [1, 2, 4, 8];

/// How many threads the computer has. 1 if it does not say.
pub fn computer_threads() -> usize {
    thread::available_parallelism().map_or(1, |threads| threads.get())
}

/// The steps a computer with so many threads has. None is above half of them,
/// so the computer can be used for other things meanwhile.
pub fn steps(threads: usize) -> Vec<usize> {
    let most = (threads / 2).max(1);
    STEPS.into_iter().filter(|&step| step <= most).collect()
}

/// What the Engine got on a computer with so many threads before there was a
/// choice. A position the player waits for still gets it.
pub fn threads_before_the_choice(threads: usize) -> usize {
    (threads / 2).clamp(1, MOST_THREADS)
}

/// How many threads the Engine gets in a run on a computer with so many: the
/// largest step that is not above what the player chose.
pub fn threads_for(chosen: Option<u32>, threads: usize) -> usize {
    let before = threads_before_the_choice(threads);
    let chosen = chosen.map_or(before, |chosen| chosen as usize);
    let steps = steps(threads).into_iter();
    steps.rev().find(|&step| step <= chosen).unwrap_or(1)
}

/// In megabytes. Stockfish says 64 is enough for a million positions.
const MEMORY: u32 = 64;

/// How good a position is for the side to move.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Score {
    /// In hundredths of a pawn.
    Pawns(i32),
    /// In moves. Negative when it is the side to move that is mated.
    Mate(i32),
}

/// One of the best moves in a position, and what the Engine expects after it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Line {
    pub score: Score,
    /// As the Engine writes them, such as `e1g1` for castling. Never empty.
    pub moves: Vec<String>,
}

pub struct Engine {
    process: Child,
    input: ChildStdin,
    output: Receiver<String>,
    /// How many lines it was last told to give.
    lines: u32,
    /// How many threads it was last told to use.
    threads: usize,
}

impl Engine {
    /// Starts the program with so many threads, and waits until it is ready.
    pub fn start(program: &Path, threads: usize) -> io::Result<Self> {
        let mut command = Command::new(program);
        command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // CREATE_NO_WINDOW, so no console window opens next to the app.
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut command, 0x0800_0000);
        let mut process = command.spawn()?;
        let input = process.stdin.take().expect("the input is piped");
        let output = process.stdout.take().expect("the output is piped");
        let (sender, lines) = mpsc::channel();
        // Reading has a thread of its own, so that waiting for it can end.
        thread::spawn(move || {
            for line in BufReader::new(output).lines().map_while(Result::ok) {
                if sender.send(line).is_err() {
                    break;
                }
            }
        });
        let mut engine = Self {
            process,
            input,
            output: lines,
            lines: 1,
            threads,
        };
        engine.ask("uci", "uciok")?;
        let options = format!(
            "setoption name Threads value {threads}\nsetoption name Hash value {MEMORY}\nisready"
        );
        engine.ask(&options, "readyok")?;
        Ok(engine)
    }

    fn is_running(&mut self) -> bool {
        matches!(self.process.try_wait(), Ok(None))
    }

    /// Changes how many threads it uses, between two positions.
    pub fn set_threads(&mut self, threads: usize) -> io::Result<()> {
        if threads != self.threads {
            let option = format!("setoption name Threads value {threads}\nisready");
            self.ask(&option, "readyok")?;
            self.threads = threads;
        }
        Ok(())
    }

    /// Makes the Engine forget what it has found. Within one game it should
    /// remember, since the positions are alike.
    pub fn new_game(&mut self) -> io::Result<()> {
        self.ask("ucinewgame\nisready", "readyok").map(drop)
    }

    /// The best moves in a legal position where the game is not over, best
    /// first, after searching about `nodes` positions. There are fewer than
    /// `lines` only when there are fewer legal moves. Stockfish stops if the
    /// position is not legal.
    pub fn judge(&mut self, fen: &str, nodes: u32, lines: u32) -> io::Result<Vec<Line>> {
        let mut question = format!("position fen {fen}\ngo nodes {nodes}");
        if lines != self.lines {
            question.insert_str(0, &format!("setoption name MultiPV value {lines}\n"));
            self.lines = lines;
        }
        let found = read_lines(&self.ask(&question, "bestmove")?);
        if found.is_empty() {
            return Err(io::Error::other("the engine found no move"));
        }
        Ok(found)
    }

    /// What the Engine says before a line that starts with `last`. An Engine
    /// that does not get there is stopped: its next answer could not be
    /// trusted either.
    fn ask(&mut self, question: &str, last: &str) -> io::Result<Vec<String>> {
        let answer = self.answer(question, last);
        if answer.is_err() {
            let _ = self.process.kill();
        }
        answer
    }

    fn answer(&mut self, question: &str, last: &str) -> io::Result<Vec<String>> {
        writeln!(self.input, "{question}")?;
        let limit = Instant::now() + TIME_LIMIT;
        let mut lines = vec![];
        loop {
            let left = limit.saturating_duration_since(Instant::now());
            match self.output.recv_timeout(left) {
                Ok(line) if line.starts_with(last) => return Ok(lines),
                Ok(line) => lines.push(line),
                Err(RecvTimeoutError::Timeout) => {
                    return Err(io::Error::new(
                        io::ErrorKind::TimedOut,
                        "the engine did not answer",
                    ));
                }
                // Stockfish says why before it stops, and then an empty line.
                Err(RecvTimeoutError::Disconnected) => {
                    lines.retain(|line| !line.is_empty());
                    let why = lines.pop().unwrap_or_default();
                    return Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        format!("the engine stopped: {why}"),
                    ));
                }
            }
        }
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // It may have stopped already.
        let _ = writeln!(self.input, "quit");
        let asked = Instant::now();
        while asked.elapsed() < QUIT_LIMIT && matches!(self.process.try_wait(), Ok(None)) {
            thread::sleep(Duration::from_millis(10));
        }
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// The Engine that judges the moves the player tries. It starts at the first one
/// that needs it, and runs until the player leaves the board: starting takes
/// about as long as judging. When the app closes, or crashes, its input ends,
/// and then Stockfish quits by itself.
#[derive(Default)]
pub struct KeptEngine(Mutex<Option<Engine>>);

impl KeptEngine {
    /// Uses the Engine that runs, or starts the program if none does. It is not
    /// kept if `ask` fails. The outer error is that it did not start.
    pub fn with<T, E>(
        &self,
        program: &Path,
        threads: usize,
        ask: impl FnOnce(&mut Engine) -> Result<T, E>,
    ) -> io::Result<Result<T, E>> {
        let mut kept = self.lock();
        let mut engine = match kept.take() {
            Some(mut engine) => {
                if engine.is_running() {
                    engine
                } else {
                    Engine::start(program, threads)?
                }
            }
            None => Engine::start(program, threads)?,
        };
        let answer = ask(&mut engine);
        if answer.is_ok() {
            *kept = Some(engine);
        }
        Ok(answer)
    }

    /// The Engine has quit when this returns, also if it was judging.
    pub fn quit(&self) {
        // Locked until it has quit.
        let mut kept = self.lock();
        drop(kept.take());
    }

    fn lock(&self) -> MutexGuard<'_, Option<Engine>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// What the Engine tells about one of its best moves while it searches.
struct Info {
    /// Among the best moves, counted from 1.
    place: u32,
    depth: u32,
    /// `None` when the score is only a bound.
    line: Option<Line>,
}

/// The lines the Engine ended with, best first. While it searches, it tells
/// them again and again, each time from the best. A search that is cut off can
/// end with a bound, or with a line it has not searched as deep as the others.
/// Then the time before counts, for all the lines: put together from different
/// times, they can have a move twice, or a score that the deeper search of
/// another line has made too high.
fn read_lines(output: &[String]) -> Vec<Line> {
    let mut times: Vec<Vec<Info>> = vec![];
    for info in output.iter().filter_map(|line| read_info(line)) {
        if info.place == 1 {
            times.push(vec![]);
        }
        if let Some(time) = times.last_mut() {
            time.push(info);
        }
    }
    let whole = |time: Vec<Info>| {
        let depth = time.first()?.depth;
        let lines = time
            .into_iter()
            .map(|info| info.line.filter(|_| info.depth == depth));
        lines.collect::<Option<Vec<_>>>()
    };
    times.into_iter().rev().find_map(whole).unwrap_or_default()
}

/// `None` for everything else the Engine says.
fn read_info(line: &str) -> Option<Info> {
    let mut words = line.split_whitespace();
    if words.next() != Some("info") {
        return None;
    }
    // An engine that gives one line may leave out the place.
    let (mut place, mut depth, mut score) = (1, 0, None);
    while let Some(word) = words.next() {
        match word {
            "multipv" => place = words.next()?.parse().ok()?,
            "depth" => depth = words.next()?.parse().ok()?,
            "score" => {
                let (unit, number) = (words.next()?, words.next()?.parse().ok()?);
                score = Some(match unit {
                    "cp" => Score::Pawns(number),
                    "mate" => Score::Mate(number),
                    _ => return None,
                });
            }
            "lowerbound" | "upperbound" => score = None,
            "pv" => {
                let moves: Vec<String> = words.map(str::to_owned).collect();
                let score = score.filter(|_| !moves.is_empty());
                let line = score.map(|score| Line { score, moves });
                return Some(Info { place, depth, line });
            }
            // The rest is free text.
            "string" => return None,
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(output: &[&str]) -> Vec<Line> {
        let output: Vec<_> = output.iter().map(|line| format!("info {line}")).collect();
        read_lines(&output)
    }

    fn line(score: Score, moves: &str) -> Line {
        Line {
            score,
            moves: moves.split(' ').map(str::to_owned).collect(),
        }
    }

    #[test]
    fn reads_scores_and_moves() {
        let rest = "nodes 933 nps 233250 hashfull 0 tbhits 0 time 4 pv e2e4 g8f6";
        for (score, expected) in [
            ("cp 30", Score::Pawns(30)),
            ("cp -35", Score::Pawns(-35)),
            ("mate 3", Score::Mate(3)),
            ("mate -2", Score::Mate(-2)),
        ] {
            let output = format!("depth 5 seldepth 4 multipv 1 score {score} {rest}");
            assert_eq!(lines(&[&output]), [line(expected, "e2e4 g8f6")], "{score}");
        }
        assert_eq!(
            lines(&["depth 5 score cp 30 wdl 1 2 3 pv e2e4"]),
            [line(Score::Pawns(30), "e2e4")]
        );
    }

    #[test]
    fn the_last_time_counts() {
        let output = [
            "depth 8 multipv 1 score cp 30 pv d5c7 e8d7",
            "depth 8 multipv 2 score cp 20 pv d5f6",
            "depth 9 multipv 1 score mate 3 pv d5f6 g7f6",
            "depth 9 multipv 2 score cp 30 pv d5c7 e8d7",
        ];
        let expected = [
            line(Score::Mate(3), "d5f6 g7f6"),
            line(Score::Pawns(30), "d5c7 e8d7"),
        ];
        assert_eq!(lines(&output), expected);
    }

    #[test]
    fn a_bound_is_not_a_score() {
        for bound in ["upperbound", "lowerbound"] {
            let output = [
                "depth 8 multipv 1 score cp 30 pv d5c7".to_owned(),
                format!("depth 9 multipv 1 score cp 54 {bound} nodes 7 pv d5f6"),
            ];
            let output = output.each_ref().map(String::as_str);
            assert_eq!(lines(&output), [line(Score::Pawns(30), "d5c7")], "{bound}");
        }
    }

    /// The first is how Stockfish ended a search of 1.5 million positions.
    #[test]
    fn the_lines_are_from_the_same_time() {
        for end in [
            [
                "depth 19 multipv 1 score cp 27 lowerbound nodes 1500876 pv f1e1 a7a5",
                "depth 19 multipv 2 score cp 22 nodes 1500876 pv h2h3 a7a5",
            ],
            [
                "depth 19 multipv 1 score cp 300 nodes 1500876 pv f1e1 a7a5",
                "depth 18 multipv 2 score cp 23 nodes 1500876 pv h2h3 a7a5",
            ],
        ] {
            let output = [
                "depth 18 multipv 1 score cp 23 nodes 1196092 pv h2h3 a7a5",
                "depth 18 multipv 2 score cp 20 nodes 1196092 pv f1e1 a7a5",
                end[0],
                end[1],
            ];
            let expected = [
                line(Score::Pawns(23), "h2h3 a7a5"),
                line(Score::Pawns(20), "f1e1 a7a5"),
            ];
            assert_eq!(lines(&output), expected, "{end:?}");
        }
    }

    #[test]
    fn the_rest_of_what_the_engine_says_is_left_out() {
        // The last two are all it says when the game is over.
        let output = [
            "info string NNUE evaluation using a score cp 30 pv e2e4",
            "info depth 10 currmove e2e4 currmovenumber 1",
            "info depth 9 multipv 1 score cp 30 nodes 7",
            "Stockfish 19 by the Stockfish developers (see AUTHORS file)",
            "",
            "info depth 0 score cp 0",
            "bestmove (none)",
        ];
        assert_eq!(read_lines(&output.map(str::to_owned)), []);
    }

    #[test]
    fn the_steps_stay_within_half_the_threads() {
        assert_eq!(steps(24), [1, 2, 4, 8]);
        assert_eq!(steps(12), [1, 2, 4]);
        assert_eq!(steps(6), [1, 2]);
        assert_eq!(steps(4), [1, 2]);
        assert_eq!(steps(3), [1]);
        assert_eq!(steps(1), [1]);
    }

    #[test]
    fn a_position_the_player_waits_for_gets_what_the_engine_got_before_the_choice() {
        assert_eq!(threads_before_the_choice(24), 4);
        assert_eq!(threads_before_the_choice(8), 4);
        // No step, and more than the largest step that is not above it.
        assert_eq!(threads_before_the_choice(6), 3);
        assert_eq!(threads_before_the_choice(2), 1);
        assert_eq!(threads_before_the_choice(1), 1);
    }

    #[test]
    fn the_engine_gets_a_step_the_computer_has() {
        // Not chosen: what the app used before, rounded down to a step.
        assert_eq!(threads_for(None, 24), 4);
        assert_eq!(threads_for(None, 6), 2);
        assert_eq!(threads_for(None, 2), 1);
        assert_eq!(threads_for(Some(8), 24), 8);
        assert_eq!(threads_for(Some(1), 24), 1);
        // A choice from another computer, or one that is no step.
        assert_eq!(threads_for(Some(8), 4), 2);
        assert_eq!(threads_for(Some(3), 24), 2);
        assert_eq!(threads_for(Some(0), 24), 1);
    }

    #[cfg(unix)]
    #[test]
    fn a_program_that_stops_is_an_error() {
        assert!(Engine::start(Path::new("true"), 1).is_err());
        assert!(Engine::start(Path::new("/no/such/program"), 1).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn the_engine_is_kept_until_it_quits_or_stops() {
        let program = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/fake-engine.sh"));
        let kept = KeptEngine::default();
        let judge = || {
            let ask = |engine: &mut Engine| {
                engine.judge(START, 1, 1)?;
                Ok::<_, io::Error>(engine.process.id())
            };
            kept.with(program, 1, ask).unwrap().unwrap()
        };
        let first = judge();
        assert_eq!(judge(), first);

        // It stopped by itself, so the next question gets a new one.
        {
            let mut engine = kept.lock();
            let process = &mut engine.as_mut().unwrap().process;
            process.kill().unwrap();
            process.wait().unwrap();
        }
        let second = judge();
        assert_ne!(second, first);

        kept.quit();
        assert!(kept.lock().is_none());
        assert_ne!(judge(), second);

        // Its next answer could not be trusted.
        let failed = kept.with(program, 1, |_| Err::<(), _>("it gave up"));
        assert_eq!(failed.unwrap(), Err("it gave up"));
        assert!(kept.lock().is_none());
    }

    /// Run it by hand: `cargo test -p chess-trainer -- --ignored never_answers`.
    #[cfg(unix)]
    #[test]
    #[ignore = "takes half a minute"]
    fn a_program_that_never_answers_is_given_up() {
        let started = Instant::now();
        let Err(error) = Engine::start(Path::new("cat"), 1) else {
            panic!("cat is no engine");
        };
        assert_eq!(error.kind(), io::ErrorKind::TimedOut);
        assert!(started.elapsed() < TIME_LIMIT + QUIT_LIMIT);
    }

    /// The program named by `STOCKFISH`. Run these by hand:
    /// `STOCKFISH=/path/to/stockfish cargo test -p chess-trainer -- --ignored stockfish_`.
    fn stockfish() -> Engine {
        let program = std::env::var("STOCKFISH").expect("STOCKFISH names the program");
        Engine::start(Path::new(&program), 1).unwrap()
    }

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_finds_mate_in_one() {
        let mut engine = stockfish();
        let mate = "6k1/5ppp/8/8/8/8/5PPP/R5K1 w - - 0 1";
        let found = engine.judge(mate, 150_000, 1).unwrap();
        assert_eq!(found, [line(Score::Mate(1), "a1a8")]);
        // The only legal move, and then it is mate.
        let mated = "1r6/8/8/8/8/8/2k5/K7 w - - 0 1";
        let found = engine.judge(mated, 150_000, 2).unwrap();
        assert_eq!(found, [line(Score::Mate(-1), "a1a2 b8a8")]);
    }

    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_gives_the_lines_asked_for() {
        let mut engine = stockfish();
        // Two moves that are about as good, so the search often ends on a bound.
        let even = "r1bq1rk1/ppp2ppp/2np1n2/2b1p3/2B1P3/2PP1N2/PP3PPP/RNBQ1RK1 w - - 0 7";
        for _ in 0..8 {
            engine.new_game().unwrap();
            let two = engine.judge(even, 1_500_000, 2).unwrap();
            assert_eq!(two.len(), 2);
            assert_ne!(two[0].moves[0], two[1].moves[0]);
            let (Score::Pawns(best), Score::Pawns(next)) = (two[0].score, two[1].score) else {
                panic!("there is no mate here: {two:?}");
            };
            assert!(best >= next);
        }
        assert_eq!(engine.judge(START, 150_000, 1).unwrap().len(), 1);
        // White castles: the king moves two squares.
        let castle = "4k3/8/8/8/8/8/4PPPP/4K2R w K - 0 1";
        let found = engine.judge(castle, 150_000, 30).unwrap();
        assert!(found.iter().any(|line| line.moves[0] == "e1g1"));
    }

    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_takes_a_new_number_of_threads() {
        let mut engine = stockfish();
        engine.set_threads(2).unwrap();
        engine.set_threads(2).unwrap();
        assert!(!engine.judge(START, 10_000, 1).unwrap().is_empty());
    }

    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_is_not_asked_what_it_cannot_judge() {
        let mut engine = stockfish();
        let stalemate = "7k/8/8/8/8/8/5q2/7K w - - 0 1";
        assert!(engine.judge(stalemate, 150_000, 1).is_err());
        assert_eq!(engine.judge(START, 150_000, 1).unwrap().len(), 1);
        let no_kings = "8/8/8/8/8/8/8/8 w - - 0 1";
        let error = engine.judge(no_kings, 150_000, 1).unwrap_err();
        assert!(error.to_string().contains("CRITICAL ERROR"), "{error}");
        assert!(engine.judge(START, 150_000, 1).is_err());
    }

    #[cfg(unix)]
    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_is_gone_when_dropped() {
        let is_running = |process: u32| {
            let asked = Command::new("kill")
                .args(["-0", &process.to_string()])
                .stderr(Stdio::null())
                .status();
            asked.unwrap().success()
        };
        let engine = stockfish();
        let process = engine.process.id();
        assert!(is_running(process));
        drop(engine);
        assert!(!is_running(process));
    }
}
