//! What taking a piece leads to.

use trainer::{ExchangeTask, Outcome, Side, exchange, exchange_in_order};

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
fn a_task_tells_who_takes_part_and_plays_all_of_it() {
    let task = read(WIN).unwrap();
    assert_eq!(task.attackers, ["f3", "g3"]);
    assert_eq!(task.defenders, ["c6"]);
    // The rook is not worth losing for the pawn, but it takes all the same.
    let fen = "6k1/5ppp/2np4/4p3/8/5N2/5PPP/4R1K1 w - - 0 1";
    let task = read(fen).unwrap();
    let gains: Vec<_> = task.exchange.steps.iter().map(|step| step.gain).collect();
    assert_eq!((gains, task.exchange.total), (vec![1, -3, 1, -5], -6));
    assert_eq!(task.outcome, Outcome::Lose);
}

#[test]
fn the_pieces_take_in_the_order_the_player_chose() {
    let in_order = |order: &str| {
        let order: Vec<_> = order.split(' ').map(str::to_owned).collect();
        exchange_in_order(WIN, "e5", &order)
    };
    let bishop_first = in_order("g3 c6 f3").unwrap();
    let last = bishop_first.steps.last().unwrap();
    assert_eq!(last.position.last_move.as_ref().unwrap().san, "Nxe5");
    assert_eq!(bishop_first.total, 3);
    for (why, order) in [
        ("not their turn", "g3 f3"),
        ("cannot reach", "f2"),
        ("nonsense", "x9"),
        ("taken already", "g3 c6 g3"),
    ] {
        assert_eq!(in_order(order), None, "{why}");
    }
}

#[test]
fn only_what_counting_answers_is_for_counting() {
    for (why, fen, outcome, is_for_counting) in [
        ("more", WIN, Outcome::Win, true),
        ("as many", EVEN, Outcome::Even, true),
        ("as many, with a queen", LOSE, Outcome::Lose, false),
        (
            "fewer, and a cheap pawn",
            "6k1/5ppp/2np4/4p3/8/5N2/5PPP/6K1 w - - 0 1",
            Outcome::Lose,
            true,
        ),
        (
            "fewer, but the first trade is even",
            "6k1/5ppp/2np4/4n3/8/5N2/5PPP/6K1 w - - 0 1",
            Outcome::Even,
            false,
        ),
        // The bishop wins by taking, but the queen after it does not.
        (
            "best to stop on the way",
            "5rk1/p7/1p5p/PPp1P1p1/2p3b1/2Q2rP1/4Bq1P/1R1R3K w - - 0 1",
            Outcome::Win,
            false,
        ),
    ] {
        let square = if why == "best to stop on the way" {
            "f3"
        } else {
            "e5"
        };
        let task = ExchangeTask::read("a", fen, square).unwrap();
        assert_eq!(task.outcome, outcome, "{why}");
        assert_eq!(task.is_for_counting(), is_for_counting, "{why}");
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
