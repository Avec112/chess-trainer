//! Asks a chess engine, such as Stockfish, through the UCI protocol.

use std::{
    io::{self, BufRead, BufReader, Read, Write},
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
};

use cozy_chess::{Board, Piece, util};

use crate::{Exercise, Motif, moves, play};

/// How far to think. A number of positions rather than a time, so the answer
/// does not depend on the computer.
const NODES: u32 = 300_000;
/// The most the opponent may be ahead after the solution, in hundredths of a
/// pawn. At 100, Stockfish expects a win in half of the games.
const MOST_BEHIND: i32 = 200;
/// The least the player is ahead after the solution of a tactic.
const LEAST_AHEAD: i32 = 200;
/// The most the player may be ahead after any other move than that. Far below
/// 100, since a longer search may find a little more.
const MOST_AHEAD_OTHERWISE: i32 = 50;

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

    /// Whether the solution is good, and in tactics also the only good one.
    pub fn accepts(&mut self, motif: Motif, exercise: &Exercise) -> io::Result<bool> {
        if motif == Motif::DefendAgainstMate {
            self.can_hold(exercise)
        } else {
            self.only_solution_wins(exercise)
        }
    }

    /// Whether the player is still in the game after the solution.
    fn can_hold(&mut self, Exercise { fen, moves, .. }: &Exercise) -> io::Result<bool> {
        let lines = self.think(1, &format!("fen {fen} moves {moves}"), "")?;
        let opponent_ahead = lines.iter().rev().find_map(|line| score(line));
        Ok(opponent_ahead.ok_or_else(no_score)? <= MOST_BEHIND)
    }

    /// Whether the player wins with each move of the solution, and with no other.
    fn only_solution_wins(&mut self, exercise: &Exercise) -> io::Result<bool> {
        let mut board = Board::from_fen(&exercise.fen, false).expect("the position was read");
        for (index, played) in exercise.moves.split(' ').enumerate() {
            // The opponent has every other move, also the first.
            if index % 2 == 1 {
                // The app always promotes to a queen.
                let choices: Vec<_> = moves(&board)
                    .filter(|(choice, _)| matches!(choice.promotion, None | Some(Piece::Queen)))
                    .map(|(choice, _)| util::display_uci_move(&board, choice).to_string())
                    .collect();
                let only_these = format!(" searchmoves {}", choices.join(" "));
                let lines = self.think(2, &format!("fen {board}"), &only_these)?;
                if !is_only_winner(&lines, played, choices.len() == 1)? {
                    return Ok(false);
                }
            }
            board = play(&board, played).expect("the moves are legal");
        }
        Ok(true)
    }

    /// What the engine tells about its `best` best moves in a position.
    fn think(&mut self, best: u32, position: &str, limits: &str) -> io::Result<Vec<String>> {
        // A new game, so earlier positions do not change the answer.
        writeln!(
            self.input,
            "setoption name MultiPV value {best}\nucinewgame\nposition {position}\ngo nodes {NODES}{limits}"
        )?;
        let mut lines = vec![];
        for line in self.output.by_ref().lines() {
            let line = line?;
            if line.starts_with("bestmove") {
                return Ok(lines);
            }
            lines.push(line);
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

fn no_score() -> io::Error {
    io::Error::other("the engine gave no score")
}

/// Whether only the solution wins, from what the engine tells about its two best
/// moves. When it does not tell enough, the answer is no.
fn is_only_winner(lines: &[String], solution: &str, is_only_move: bool) -> io::Result<bool> {
    // The last exact score of each rank. A bound is not a score.
    let last = |rank| {
        lines.iter().rev().find_map(|line| {
            let is_exact = !line.contains("bound");
            (word_after(line, "multipv")? == rank && is_exact)
                .then_some((word_after(line, "pv")?, score(line)?))
        })
    };
    let (best, ahead) = last("1").ok_or_else(no_score)?;
    let other_loses = match last("2") {
        // While the order changes, a move can have both ranks for a moment.
        Some((other, ahead)) => other != solution && ahead <= MOST_AHEAD_OTHERWISE,
        None => is_only_move,
    };
    Ok(best == solution && ahead >= LEAST_AHEAD && other_loses)
}

fn word_after<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    line.split_whitespace()
        .skip_while(|word| *word != name)
        .nth(1)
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
    use super::{is_only_winner, score};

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

    /// Whether `d5c7` is the only winner.
    fn wins(lines: &[&str], is_only_move: bool) -> bool {
        let lines: Vec<_> = lines.iter().map(|line| format!("info {line}")).collect();
        is_only_winner(&lines, "d5c7", is_only_move).unwrap()
    }

    #[test]
    fn a_tactic_wins_only_with_the_solution() {
        let solution = "depth 9 multipv 1 score cp 200 nodes 7 pv d5c7 e8d7";
        let other = "depth 9 multipv 2 score cp 50 nodes 7 pv d5f6 g7f6";
        assert!(wins(&[solution, other], false));
        for lines in [
            // The solution does not win.
            ["multipv 1 score cp 199 pv d5c7", other],
            // Another move is good too.
            [solution, "multipv 2 score cp 51 pv d5f6"],
            [solution, "multipv 2 score mate 9 pv d5f6"],
            // Another move is better.
            [
                "multipv 1 score cp 900 pv d5f6",
                "multipv 2 score cp 0 pv d5c7",
            ],
            // The best other move is not known.
            [solution, "multipv 2 score cp 0 pv d5c7"],
            [solution, "multipv 2 score cp 0 lowerbound pv d5f6"],
        ] {
            assert!(!wins(&lines, false), "{lines:?}");
        }
        assert!(wins(&[solution], true));
    }

    #[test]
    fn the_last_exact_scores_count() {
        let lines = [
            "depth 8 multipv 1 score cp 30 pv d5c7",
            "depth 8 multipv 2 score cp 90 pv d5f6",
            "depth 9 multipv 1 score mate 3 pv d5c7",
            "depth 9 multipv 2 score cp -20 pv d5f6",
            "depth 10 multipv 1 score cp 10 upperbound pv d5c7",
        ];
        assert!(wins(&lines, false));
        assert!(is_only_winner(&[], "d5c7", true).is_err());
    }
}
