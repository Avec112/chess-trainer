//! What taking a piece leads to.

use trainer::{ExchangeTask, Missing, Outcome, Side, exchange};

const WIN: &str = "6k1/5ppp/2n5/4n3/8/5NB1/5PPP/6K1 w - - 0 1";
const EVEN: &str = "6k1/5ppp/2n5/4n3/8/5N2/5PPP/6K1 w - - 0 1";
const LOSE: &str = "6k1/5ppp/3p4/4p3/8/8/4QPPP/6K1 w - - 0 1";

/// The captures with what each wins, and the sum.
fn played(fen: &str, square: &str) -> (Vec<(String, i32)>, i32) {
    let exchange = exchange(fen, square).unwrap();
    let steps = exchange.steps.into_iter().map(|step| {
        let san = step.position.last_move.unwrap().san;
        (san, step.gain)
    });
    (steps.collect(), exchange.total)
}

fn assert_played(fen: &str, square: &str, steps: &[(&str, i32)], total: i32) {
    let steps = steps.iter().map(|&(san, gain)| (san.to_owned(), gain));
    assert_eq!(played(fen, square), (steps.collect(), total), "{fen}");
}

fn read(fen: &str) -> Option<ExchangeTask> {
    ExchangeTask::read("a", fen, "e5")
}

#[test]
fn more_attackers_win_and_as_many_are_even() {
    assert_played(WIN, "e5", &[("Nxe5", 3), ("Nxe5", -3), ("Bxe5", 3)], 3);
    assert_played(EVEN, "e5", &[("Nxe5", 3), ("Nxe5", -3)], 0);
}

#[test]
fn an_expensive_piece_loses_and_a_cheap_one_wins() {
    assert_played(LOSE, "e5", &[("Qxe5", 1), ("dxe5", -9)], -8);
    let pawn = "6k1/5ppp/2np4/4n3/3P4/8/5PPP/6K1 w - - 0 1";
    assert_played(pawn, "e5", &[("dxe5", 3), ("dxe5", -1)], 2);
}

#[test]
fn the_opponent_does_not_take_back_at_a_loss() {
    // The queen would be lost for a knight.
    let fen = "6k1/4qppp/8/4p3/8/5NB1/5PPP/6K1 w - - 0 1";
    assert_played(fen, "e5", &[("Nxe5", 1)], 1);
}

#[test]
fn it_is_the_same_for_black() {
    let fen = "6k1/5ppp/5nb1/8/4N3/2N5/5PPP/6K1 b - - 0 1";
    assert_played(fen, "e4", &[("Nxe4", 3), ("Nxe4", -3), ("Bxe4", 3)], 3);
    let task = ExchangeTask::read("a", fen, "e4").unwrap();
    assert_eq!((task.side, task.outcome), (Side::Black, Outcome::Win));
}

#[test]
fn a_pinned_piece_cannot_take_back() {
    let fen = "4k3/8/2n5/1B2p3/8/5N2/8/4K3 w - - 0 1";
    assert_played(fen, "e5", &[("Nxe5", 1)], 1);
    assert_eq!(read(fen), None);
}

#[test]
fn a_king_cannot_take_what_is_defended() {
    let fen = "8/8/3k4/4p3/8/5N2/8/4R1K1 w - - 0 1";
    assert_played(fen, "e5", &[("Nxe5", 1)], 1);
    assert_eq!(read(fen), None);
}

#[test]
fn nothing_to_take_gives_nothing() {
    for (fen, square) in [
        (EVEN, "e4"),
        (EVEN, "f3"),
        (EVEN, "c6"),
        (EVEN, "x9"),
        ("nonsense", "e5"),
    ] {
        assert_eq!(exchange(fen, square), None, "{square}");
        assert_eq!(ExchangeTask::read("a", fen, square), None, "{square}");
    }
}

#[test]
fn a_task_counts_and_tells_what_is_missing() {
    let rook = "6k1/5ppp/2n5/4n3/8/8/5PPP/4R1K1 w - - 0 1";
    for (fen, count, outcome, missing, counting_is_right) in [
        (WIN, (2, 1), Outcome::Win, None, true),
        (EVEN, (1, 1), Outcome::Even, None, true),
        (
            LOSE,
            (1, 1),
            Outcome::Lose,
            Some(Missing::CheaperPiece),
            false,
        ),
        (rook, (1, 1), Outcome::Lose, Some(Missing::Attacker), false),
        // Fewer, but the player can stop after the first trade.
        (
            "6k1/5ppp/2np4/4n3/8/5N2/5PPP/6K1 w - - 0 1",
            (1, 2),
            Outcome::Even,
            None,
            false,
        ),
    ] {
        let task = read(fen).unwrap();
        assert_eq!((task.attackers, task.defenders), count, "{fen}");
        assert_eq!((task.outcome, task.missing), (outcome, missing), "{fen}");
        assert_eq!(task.counting_is_right(), counting_is_right, "{fen}");
    }
}

#[test]
fn there_is_no_task_where_counting_is_not_simple() {
    for (why, fen) in [
        ("a king attacks", "6k1/8/8/4p3/4K3/8/8/8 w - - 0 1"),
        ("a pinned attacker", "6k1/1b6/8/4p3/8/5N2/6K1/8 w - - 0 1"),
        ("a piece behind", "6k1/8/8/4p3/8/8/4R3/4R1K1 w - - 0 1"),
        ("a defender behind", "4r1k1/4r3/8/4p3/8/5N2/8/6K1 w - - 0 1"),
        (
            "the player is in check",
            "6k1/8/8/4p3/8/5N2/8/r5K1 w - - 0 1",
        ),
        ("nothing attacks it", "6k1/8/8/4p3/8/8/8/6K1 w - - 0 1"),
    ] {
        assert_eq!(read(fen), None, "{why}");
    }
    let promotes = "1r4k1/P7/8/8/8/8/8/6K1 w - - 0 1";
    assert_eq!(ExchangeTask::read("a", promotes, "b8"), None);
}
