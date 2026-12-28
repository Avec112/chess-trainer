//! The tactic in a line of three moves. `make-packs` tests the same rules on
//! more puzzles, through what it picks.

use cozy_chess::{Board, util};
use trainer::{Motif, tactic};

/// The tactic in a puzzle from Lichess: the position, and the opponent's last
/// move before the line.
fn found(fen: &str, moves: &str) -> Option<Motif> {
    let mut board = Board::from_fen(fen, false).unwrap();
    let (last, line) = moves.split_once(' ').unwrap();
    board.play(util::parse_uci_move(&board, last).unwrap());
    tactic(&board.to_string(), line)
}

#[test]
fn names_the_tactic_in_a_line() {
    for (motif, fen, moves) in [
        // The knight checks the king and attacks a rook.
        (
            Motif::Fork,
            "1rr3k1/3bppbp/3p1np1/1B1N4/P2BP3/5P2/P2R2PP/R5K1 b - - 0 21",
            "d7b5 d5e7 g8f8 e7c8",
        ),
        // The pinned queen cannot get away.
        (
            Motif::Pin,
            "rn2kb1r/ppp1n2p/5pq1/3p1b2/3P3Q/8/PPP1BPPP/RNB1R1K1 b kq - 2 10",
            "b8c6 e2h5 e8c8 h5g6",
        ),
        // The king steps aside, and the rook behind it falls.
        (
            Motif::Skewer,
            "1r3k2/1p1q1p2/p2p1np1/2pP2bp/2P1P1n1/1PQ3P1/P3N1K1/3N1R1R b - - 11 28",
            "f6e4 c3h8 f8e7 h8b8",
        ),
        // The bishop opens the line from rook to rook.
        (
            Motif::DiscoveredAttack,
            "2kr1b1R/p5p1/8/3P1p2/8/4B3/PPPK1P2/8 w - - 1 25",
            "c2c4 f8b4 d2d3 d8h8",
        ),
    ] {
        assert_eq!(found(fen, moves), Some(motif), "{moves}");
    }
}

#[test]
fn names_nothing_without_one_tactic_that_wins_something() {
    for (fen, moves) in [
        // The first move already takes a rook.
        (
            "r3k2r/pppbqpQp/1b6/1B1p4/3Pn3/8/PP3PPP/RNB2RK1 b kq - 0 12",
            "d7b5 g7h8 e8d7 h8a8",
        ),
        // The knight opens a check from the queen, and also forks the queen and the king.
        (
            "r5q1/pp4pk/2p3Np/5Q2/4r3/8/6PP/R6K b - - 3 28",
            "g8e6 g6f8 h7g8 f8e6",
        ),
        // The rook could mate on e8 instead of the fork.
        (
            "6k1/5ppp/8/r2N4/2r5/8/8/4R2K b - - 0 30",
            "a5a4 d5b6 h7h6 b6c4",
        ),
        // Not three moves.
        (
            "1rr3k1/3bppbp/3p1np1/1B1N4/P2BP3/5P2/P2R2PP/R5K1 b - - 0 21",
            "d7b5 d5e7 g8f8",
        ),
    ] {
        assert_eq!(found(fen, moves), None, "{moves}");
    }
    assert_eq!(tactic("not a position", "d5e7 g8f8 e7c8"), None);
}
