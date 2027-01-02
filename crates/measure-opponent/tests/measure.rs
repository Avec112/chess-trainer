use fastrand::Rng;
use measure_opponent::{
    Judged, Sampled, best, measure, opponent, played, random, read_chances, read_judged, sample,
};
use trainer::{Level, Weakness};

const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

/// A game where the knights go out and home again, 12 moves for each side, and
/// every clock shows `clock`.
fn game(event: &str, white: u32, black: u32, clock: &str) -> String {
    let sans = ["Nf3", "Nf6", "Ng1", "Ng8"].into_iter().cycle().take(24);
    let moves: Vec<_> = sans
        .enumerate()
        .map(|(index, san)| {
            let dots = if index % 2 == 0 { "." } else { "..." };
            format!("{}{dots} {san} {{ [%clk {clock}] }}", index / 2 + 1)
        })
        .collect();
    with_moves(event, white, black, &format!("{} 1-0", moves.join(" ")))
}

fn with_moves(event: &str, white: u32, black: u32, moves: &str) -> String {
    format!(
        "[Event \"Rated {event} game\"]\n[WhiteElo \"{white}\"]\n[BlackElo \"{black}\"]\n\n{moves}\n\n"
    )
}

fn sampled(pgn: &str, per_level: usize, to_tune: usize) -> Vec<Sampled> {
    sample(pgn.as_bytes(), per_level, to_tune, &mut Rng::with_seed(7)).unwrap()
}

#[test]
fn one_position_after_the_opening_is_picked_from_a_game() {
    let found = sampled(&game("Rapid", 900, 1000, "0:05:00"), 5, 5);
    let [one] = &found[..] else {
        panic!("{found:?}");
    };
    assert_eq!(one.level, Level::Beginner);
    let number = one.fen.rsplit(' ').next().unwrap();
    assert!((10..=12).contains(&number.parse().unwrap()), "{}", one.fen);
    assert!(["g1f3", "f3g1", "g8f6", "f6g8"].contains(&one.played.as_str()));
}

#[test]
fn games_that_do_not_suit_are_left_out() {
    let whole = game("Rapid", 900, 900, "0:05:00");
    for pgn in [
        game("Blitz", 900, 900, "0:05:00"),
        game("Bullet", 900, 900, "0:05:00"),
        game("Rapid", 900, 1200, "0:05:00"),
        game("Rapid", 2100, 2100, "0:05:00"),
        game("Rapid", 900, 900, "0:00:59"),
        whole.replace("[WhiteElo", "[WhiteTitle \"BOT\"]\n[WhiteElo"),
        // Cut off.
        whole.trim_end().trim_end_matches("1-0").to_owned(),
        // Over before move 10.
        with_moves("Rapid", 900, 900, "1. e4 { [%clk 0:05:00] } 1-0"),
        // Without clocks.
        with_moves("Rapid", 900, 900, "1. e4 e5 1-0"),
    ] {
        assert_eq!(sampled(&pgn, 5, 5), [], "{pgn}");
    }
}

#[test]
fn a_part_is_kept_to_check_and_the_same_seed_gives_the_same() {
    let pgn = game("Classical", 1200, 1200, "0:05:00").repeat(20)
        + &game("Rapid", 1600, 1600, "1:00:00").repeat(2);
    let found = sampled(&pgn, 6, 4);
    let count = |level, to_tune| {
        let of = |one: &&Sampled| one.level == level && one.to_tune == to_tune;
        found.iter().filter(of).count()
    };
    assert_eq!(count(Level::Improving, true), 4);
    assert_eq!(count(Level::Improving, false), 2);
    assert_eq!(count(Level::Experienced, true), 2);
    assert_eq!(found, sampled(&pgn, 6, 4));
}

#[test]
fn there_are_never_more_than_asked_for() {
    let pgn = game("Rapid", 1200, 1200, "0:05:00").repeat(50);
    for seed in 0..20 {
        let found = sample(pgn.as_bytes(), 3, 2, &mut Rng::with_seed(seed)).unwrap();
        assert_eq!(found.len(), 3, "{seed}");
    }
}

#[test]
fn castling_and_promotion_are_written_as_the_engine_writes_them() {
    let clock = "{ [%clk 0:05:00] }";
    let moves = "e4 e5 Nf3 Nf6 Bc4 Bc5 a3 a6 a4 a5 b3 b6 h3 h6 g3 g6 d3 d6 O-O";
    let moves: Vec<_> = moves
        .split(' ')
        .map(|san| format!("{san} {clock}"))
        .collect();
    let found = sampled(
        &with_moves("Rapid", 900, 900, &(moves.join(" ") + " 1-0")),
        1,
        1,
    );
    assert_eq!(found[0].played, "e1g1");

    let moves = "h4 g5 hxg5 h6 gxh6 Nf6 h7 Ng8 a3 a6 a4 a5 b3 b6 c3 c6 d3 d6 hxg8=Q";
    let moves: Vec<_> = moves
        .split(' ')
        .map(|san| format!("{san} {clock}"))
        .collect();
    let found = sampled(
        &with_moves("Rapid", 900, 900, &(moves.join(" ") + " 1-0")),
        1,
        1,
    );
    assert_eq!(found[0].played, "h7g8q");
}

/// `moves` and `shallow` as they are in the file.
fn judged(played: &str, moves: &str, shallow: &str) -> Judged {
    let row = format!("beginner\ttune\t{START}\t{played}\t{moves}\t{shallow}");
    let judged: Judged = row.parse().unwrap();
    assert_eq!(judged.to_string(), row);
    judged
}

#[test]
fn a_row_that_is_cut_off_is_an_error() {
    for row in [
        "",
        "beginner\ttune\tfen\te2e4",
        "beginner\ttune\tfen\te2e4\td2d4:1\td2d4:1",
        "beginner\ttune\tfen\te2e4\te2e4:\te2e4:1",
    ] {
        assert!(row.parse::<Judged>().is_err(), "{row}");
    }
}

#[test]
fn a_judged_row_that_contradicts_itself_is_an_error() {
    let row = |fen: &str, played: &str, moves: &str, shallow: &str| {
        format!("beginner\ttune\t{fen}\t{played}\t{moves}\t{shallow}\n")
    };
    let good = row(START, "e2e4", "e2e4:20 d2d4:10", "d2d4:10");
    assert_eq!(read_judged(&good.repeat(2)).unwrap().len(), 2);

    let mate = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";
    let stalemate = "7k/5Q2/6K1/8/8/8/8/8 b - - 0 1";
    for (wrong, why) in [
        (row(START, "e2e4", "e2e4:20", "d2d4:10"), "d2d4"),
        (row(START, "e2e4", "d2d4:10", "d2d4:10"), "e2e4"),
        (row(START, "e2e4", "e2e4:20 e2e5:10", "e2e4:20"), "e2e5"),
        (row(START, "e2e4", "", "e2e4:20"), "not a judged position"),
        (row(START, "e2e4", "e2e4:20", ""), "not a judged position"),
        (row("nonsense", "e2e4", "e2e4:20", "e2e4:20"), "not legal"),
        (row(mate, "e2e4", "e2e4:20", "e2e4:20"), "game is over"),
        (row(stalemate, "h8g8", "h8g8:0", "h8g8:0"), "game is over"),
    ] {
        let error = read_judged(&(good.clone() + &wrong)).unwrap_err();
        assert!(error.starts_with("row 2: "), "{error}");
        assert!(error.contains(why), "{error}");
    }
}

#[test]
fn what_players_lose_is_measured() {
    let positions = [
        // The best move.
        judged("e2e4", "e2e4:0 d2d4:0 a2a3:-300", "e2e4:0"),
        // A piece is given away.
        judged("a2a3", "e2e4:0 d2d4:0 a2a3:-300", "e2e4:0"),
        // One is not won.
        judged("a2a3", "e2e4:300 d2d4:0 a2a3:0", "e2e4:300"),
        // Mate in one is missed.
        judged("d2d4", "e2e4:#1 d2d4:900 a2a3:800", "e2e4:#1"),
        // Mate in one is allowed.
        judged("a2a3", "e2e4:-900 d2d4:-950 a2a3:#-1", "e2e4:-900"),
    ];
    let positions: Vec<_> = positions.iter().collect();
    let moves: Vec<_> = positions.iter().map(|judged| played(judged)).collect();
    let players = measure(&positions, &moves);
    assert_eq!(players.loses_piece.value, 40.0);
    assert_eq!(players.misses_mate.unwrap().value, 100.0);
    assert_eq!(players.allows_mate.value, 20.0);
    assert_eq!(players.same.value, 100.0);
    // Three pawns are 25 points of the chance of winning, and the others under 5.
    assert_eq!(players.loses.map(|it| it.value), [40.0; 3]);

    let moves: Vec<_> = positions.iter().map(|judged| best(judged)).collect();
    let best = measure(&positions, &moves);
    assert_eq!((best.loss.value, best.same.value), (0.0, 20.0));
    assert_eq!(best.misses_mate.unwrap().value, 0.0);

    let moves: Vec<_> = positions.iter().map(|judged| random(judged)).collect();
    let random = measure(&positions, &moves);
    assert!((random.same.value - 100.0 / 3.0).abs() < 1e-9);
}

#[test]
fn the_uncertainty_shrinks_with_more_positions() {
    let good = judged("e2e4", "e2e4:0 a2a3:-300", "e2e4:0");
    let bad = judged("a2a3", "e2e4:0 a2a3:-300", "e2e4:0");
    let uncertainty = |times: usize| {
        let positions = [&good, &bad].repeat(times);
        let moves: Vec<_> = positions.iter().map(|judged| best(judged)).collect();
        measure(&positions, &moves).same.uncertainty
    };
    assert!((uncertainty(50) - 9.8).abs() < 0.01);
    assert!((uncertainty(200) - 4.9).abs() < 0.01);
}

#[test]
fn the_opponent_plays_as_in_the_app() {
    let judged = judged(
        "a2a3",
        "e2e4:20 d2d4:10 a2a3:-300",
        "e2e4:20 d2d4:10 a2a3:-300",
    );
    let weakness = Weakness::of(Level::Beginner);
    let moves = opponent(&judged, weakness, &mut Rng::with_seed(1));
    let places: Vec<_> = moves.iter().map(|(place, _)| *place).collect();
    assert_eq!(places, [0, 1]);
    assert!((moves.iter().map(|(_, chance)| chance).sum::<f64>() - 1.0).abs() < 1e-9);
}

#[test]
fn the_moves_of_another_program_must_fit_the_positions() {
    let positions = [judged("e2e4", "e2e4:20 d2d4:10", "e2e4:20")];
    let read = |rows: &str| read_chances(rows, &positions);
    let row = format!("beginner\t{START}\td2d4:0.75 e2e4:0.25\n");
    assert_eq!(read(&row).unwrap(), [vec![(1, 0.75), (0, 0.25)]]);
    for wrong in [
        String::new(),
        row.repeat(2),
        row.replace("beginner", "improving"),
        row.replace("KQkq", "-"),
        row.replace("d2d4", "a2a3"),
        row.replace("0.75", ""),
    ] {
        assert!(read(&wrong).is_err(), "{wrong}");
    }
}

#[test]
fn the_chances_of_another_program_must_add_up_to_one() {
    let positions = [
        judged("e2e4", "e2e4:20 d2d4:10 a2a3:0", "e2e4:20"),
        judged("e2e4", "e2e4:20 d2d4:10 a2a3:0", "e2e4:20"),
    ];
    let good = format!("beginner\t{START}\te2e4:1\n");
    let read = |chances: &str| {
        let row = format!("beginner\t{START}\t{chances}\n");
        read_chances(&(good.clone() + &row), &positions)
    };
    for right in [
        "e2e4:1",
        "e2e4:1 d2d4:0",
        // With six decimals, as Maia-3's were written.
        "e2e4:0.333333 d2d4:0.333333 a2a3:0.333333",
        "e2e4:0.666667 d2d4:0.166667 a2a3:0.166667",
    ] {
        assert!(read(right).is_ok(), "{right}");
    }
    for (wrong, why) in [
        ("e2e4:2", "e2e4"),
        ("e2e4:-0.5 d2d4:1.5", "e2e4"),
        ("e2e4:NaN", "e2e4"),
        ("e2e4:0.5 d2d4:inf", "d2d4"),
        ("e2e4:0.5 d2d4:0.499", "add up to 0.999"),
        ("e2e4:0.5 d2d4:0.501", "add up to 1.001"),
    ] {
        let error = read(wrong).unwrap_err();
        assert!(error.starts_with("row 2: "), "{error}");
        assert!(error.contains(why), "{error}");
    }
}
