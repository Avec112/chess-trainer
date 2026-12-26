//! Asks a chess engine, such as Stockfish, through the UCI protocol.

use std::{
    io::{self, BufRead, BufReader, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use crate::Exercise;

/// How far to think. A number of positions rather than a time, so the answer
/// does not depend on the computer.
const NODES: u32 = 300_000;
/// The most the opponent may be ahead after the solution, in hundredths of a
/// pawn. At 100, Stockfish expects a win in half of the games.
const MOST_BEHIND: i32 = 200;

pub struct Engine {
    process: Child,
    input: ChildStdin,
    output: BufReader<ChildStdout>,
}

impl Engine {
    pub fn start(path: &str) -> io::Result<Self> {
        let mut process = Command::new(path)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let input = process.stdin.take().expect("the input is piped");
        let output = process.stdout.take().expect("the output is piped");
        Ok(Self {
            process,
            input,
            output: BufReader::new(output),
        })
    }

    /// Whether the player is still in the game after the solution.
    pub fn can_hold(&mut self, exercise: &Exercise) -> io::Result<bool> {
        let Exercise { fen, moves, .. } = exercise;
        // A new game, so earlier positions do not change the answer.
        writeln!(
            self.input,
            "ucinewgame\nposition fen {fen} moves {moves}\ngo nodes {NODES}"
        )?;
        let mut opponent_ahead = None;
        let mut line = String::new();
        while self.output.read_line(&mut line)? > 0 {
            if line.starts_with("bestmove") {
                let ahead =
                    opponent_ahead.ok_or_else(|| io::Error::other("the engine gave no score"))?;
                return Ok(ahead <= MOST_BEHIND);
            }
            opponent_ahead = score(&line).or(opponent_ahead);
            line.clear();
        }
        Err(io::ErrorKind::UnexpectedEof.into())
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        // It may have stopped by itself.
        let _ = self.process.kill();
        let _ = self.process.wait();
    }
}

/// The score in a line from the engine, for the side to move. A mate is as far
/// ahead or behind as possible.
fn score(line: &str) -> Option<i32> {
    let mut words = line.split_whitespace().skip_while(|word| *word != "score");
    let (kind, number) = (words.nth(1)?, words.next()?.parse::<i32>().ok()?);
    match kind {
        "cp" => Some(number),
        "mate" if number > 0 => Some(i32::MAX),
        "mate" => Some(i32::MIN),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::score;

    #[test]
    fn reads_scores() {
        assert_eq!(
            score("info depth 9 score cp -35 nodes 7 pv e2e4"),
            Some(-35)
        );
        assert_eq!(score("info depth 9 score mate 3 nodes 7"), Some(i32::MAX));
        assert_eq!(score("info depth 9 score mate -2 nodes 7"), Some(i32::MIN));
        assert_eq!(score("info string score"), None);
        assert_eq!(score("bestmove e2e4"), None);
    }
}
