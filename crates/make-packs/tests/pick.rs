use make_packs::{Motif, pick};
use trainer::Level;

const HEADER: &str = "PuzzleId,FEN,Moves,Rating,RatingDeviation,Popularity,NbPlays,Themes,GameUrl";

/// Puzzles from the database: id, position, moves and themes.
const MATE_IN_ONE: [&str; 4] = [
    "000rZ",
    "2kr1b1r/p1p2pp1/2pqb3/7p/3N2n1/2NPB3/PPP2PPP/R2Q1RK1 w - - 2 13",
    "d4e6 d6h2",
    "mate mateIn1",
];
const MATE_IN_TWO: [&str; 4] = [
    "00Cfq",
    "6k1/ppR2pp1/4p1p1/4P1N1/3r2P1/1P4K1/P6r/8 b - - 5 30",
    "h2e2 c7c8 d4d8 c8d8",
    "mate mateIn2",
];
const DEFENCE: [&str; 4] = [
    "1gQPn",
    "3R2rk/8/7r/PP6/4pp1B/5bP1/5P2/4R1K1 b - - 4 37",
    "h6h4 d8g8 h8g8 g3h4",
    "crushing",
];

/// A good puzzle, rated for Beginner.
fn row(puzzle: [&str; 4]) -> String {
    rated(puzzle, "900,80,95,1000")
}

/// `numbers` are the rating, its deviation, the popularity and the plays.
fn rated([id, fen, moves, themes]: [&str; 4], numbers: &str) -> String {
    format!("{id},{fen},{moves},{numbers},{themes},https://lichess.org\n")
}

/// What is picked from the rows: the Motif, the Level and the row in a pack.
fn picked(rows: &str) -> Vec<(Motif, Level, String)> {
    at_most(rows, 100)
}

fn at_most(rows: &str, most: usize) -> Vec<(Motif, Level, String)> {
    pick(format!("{HEADER}\n{rows}").as_bytes(), most)
        .unwrap()
        .into_iter()
        .flat_map(|group| {
            group
                .exercises
                .into_iter()
                .map(move |exercise| (group.motif, group.level, exercise.to_string()))
        })
        .collect()
}

#[test]
fn picks_each_motif() {
    let rows = [DEFENCE, MATE_IN_TWO, MATE_IN_ONE].map(row).concat();
    let expected = [
        // Many moves stop this mate, so missing it is no defence.
        (Motif::MateInOne, MATE_IN_ONE, "d4e6 d6h2"),
        (Motif::MateInTwo, MATE_IN_TWO, "h2e2 c7c8 d4d8 c8d8"),
        // Only the defence itself, not what comes after it.
        (Motif::DefendAgainstMate, DEFENCE, "h6h4 d8g8"),
    ]
    .map(|(motif, [id, fen, ..], moves)| (motif, Level::Beginner, format!("{id},{fen},{moves}")));
    assert_eq!(picked(&rows), expected);
}

#[test]
fn the_rating_decides_the_level() {
    for (rating, level) in [
        (999, Some(Level::Beginner)),
        (1000, Some(Level::Improving)),
        (1399, Some(Level::Improving)),
        (1400, Some(Level::Experienced)),
        (1799, Some(Level::Experienced)),
        (1800, None),
    ] {
        let rows = rated(MATE_IN_ONE, &format!("{rating},90,90,500"));
        let levels: Vec<_> = picked(&rows).iter().map(|picked| picked.1).collect();
        assert_eq!(levels, Vec::from_iter(level), "{rating}");
    }
}

#[test]
fn leaves_out_puzzles_of_unsure_quality() {
    for numbers in ["900,91,90,500", "900,90,89,500", "900,90,90,499"] {
        assert_eq!(picked(&rated(MATE_IN_ONE, numbers)), [], "{numbers}");
    }
}

#[test]
fn leaves_out_solutions_that_the_rules_do_not_confirm() {
    let [id, fen, _, themes] = MATE_IN_ONE;
    // Not mate, not legal, and not a move.
    for moves in ["d4e6 d6d3", "d4e6 d6a1", "d4e6 mate", "d4e6"] {
        assert_eq!(picked(&row([id, fen, moves, themes])), [], "{moves}");
    }
}

#[test]
fn leaves_out_mates_in_two_with_more_than_one_first_move() {
    // The rook on c1 can cut the king off just as well as the one on b1.
    let puzzle = [
        "made up",
        "7k/8/R7/8/8/8/6K1/1RR5 b - - 0 40",
        "h8g7 b1b7 g7h8 a6a8",
        "mate mateIn2",
    ];
    assert_eq!(picked(&row(puzzle)), []);
}

#[test]
fn leaves_out_defences_when_other_moves_stop_the_mate() {
    let puzzle = [
        "Y9Pu0",
        "6k1/5pp1/p3p2p/4Pn1P/5P2/3N4/1q4P1/3Q2K1 b - - 2 35",
        "f5e3 d3b2 e3d1 b2d1",
        "advantage",
    ];
    assert_eq!(picked(&row(puzzle)), []);
}

#[test]
fn leaves_out_solutions_that_do_not_promote_to_a_queen() {
    let puzzle = [
        "02I5f",
        "rr2k3/2p2PQ1/2n5/2n1p1p1/2Pp4/p2P4/P4PK1/8 b - - 0 39",
        "e8d8 f7f8r",
        "mate mateIn1",
    ];
    assert_eq!(picked(&row(puzzle)), []);
}

#[test]
fn picks_no_position_twice_and_not_more_than_asked_for() {
    let again = ["other", MATE_IN_ONE[1], MATE_IN_ONE[2], MATE_IN_ONE[3]];
    let rows = [MATE_IN_ONE, again].map(row).concat();
    assert_eq!(picked(&rows).len(), 1);
    assert_eq!(at_most(&rows, 0), []);
}

#[test]
fn refuses_a_file_that_is_not_the_puzzle_database() {
    assert!(pick("PuzzleId,Moves,FEN\n".as_bytes(), 1).is_err());
    assert!(pick(format!("{HEADER}\nnot a puzzle\n").as_bytes(), 1).is_err());
}

/// White missed that the queen mates on h2, and only g3 stops it.
const MISSED: [&str; 4] = [
    "gjLgJ",
    "1b1r1rk1/pp3ppp/2p2nn1/4q3/8/1PN1PB2/PBP2PPP/1R2QRK1 w - - 4 16",
    "c3e4 e5h2",
    "mate mateIn1",
];

#[test]
fn a_missed_mate_threat_becomes_a_defence_for_the_engine_to_judge() {
    // How popular the puzzle is says nothing about the defence.
    let rows = format!("{HEADER}\n{}", rated(MISSED, "900,90,10,20"));
    let groups = pick(rows.as_bytes(), 100).unwrap();
    let mut picked = groups
        .into_iter()
        .filter(|group| !group.exercises.is_empty());
    let group = picked.next().unwrap();
    assert!(picked.next().is_none(), "one puzzle gives one exercise");
    assert_eq!(group.motif, Motif::DefendAgainstMate);
    assert_eq!(group.exercises[0].moves, "g2g3");
    assert!(group.exercises[0].needs_engine);
}
