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
    pick(format!("{HEADER}\n{rows}").as_bytes(), |_| most)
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
    assert!(pick("PuzzleId,Moves,FEN\n".as_bytes(), |_| 1).is_err());
    assert!(pick(format!("{HEADER}\nnot a puzzle\n").as_bytes(), |_| 1).is_err());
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
    let groups = pick(rows.as_bytes(), |_| 100).unwrap();
    let mut picked = groups
        .into_iter()
        .filter(|group| !group.exercises.is_empty());
    let group = picked.next().unwrap();
    assert!(picked.next().is_none(), "one puzzle gives one exercise");
    assert_eq!(group.motif, Motif::DefendAgainstMate);
    assert_eq!(group.exercises[0].moves, "g2g3");
    assert!(group.exercises[0].needs_engine);
}

/// Puzzles that Lichess has tagged with a tactic, and the rules agree.
const TACTICS: [(Motif, [&str; 4]); 6] = [
    // The knight checks the king and attacks a rook.
    (
        Motif::Fork,
        [
            "00BNd",
            "1rr3k1/3bppbp/3p1np1/1B1N4/P2BP3/5P2/P2R2PP/R5K1 b - - 0 21",
            "d7b5 d5e7 g8f8 e7c8",
            "advantage fork middlegame short",
        ],
    ),
    // The pinned queen cannot get away.
    (
        Motif::Pin,
        [
            "0KJgY",
            "rn2kb1r/ppp1n2p/5pq1/3p1b2/3P3Q/8/PPP1BPPP/RNB1R1K1 b kq - 2 10",
            "b8c6 e2h5 e8c8 h5g6",
            "advantage opening pin short",
        ],
    ),
    // The pinned queen takes the rook, and is taken back.
    (
        Motif::Pin,
        [
            "01fG3",
            "1k2Q3/1qp5/1p3p1p/4p3/8/2P1n3/PP1R2rP/7K b - - 3 31",
            "b7c8 d2d8 c8d8 e8d8",
            "advantage endgame master pin short",
        ],
    ),
    // The king steps aside, and the rook behind it falls.
    (
        Motif::Skewer,
        [
            "00KMV",
            "1r3k2/1p1q1p2/p2p1np1/2pP2bp/2P1P1n1/1PQ3P1/P3N1K1/3N1R1R b - - 11 28",
            "f6e4 c3h8 f8e7 h8b8",
            "crushing middlegame short skewer",
        ],
    ),
    // The bishop opens the line from rook to rook.
    (
        Motif::DiscoveredAttack,
        [
            "00R2A",
            "2kr1b1R/p5p1/8/3P1p2/8/4B3/PPPK1P2/8 w - - 1 25",
            "c2c4 f8b4 d2d3 d8h8",
            "crushing discoveredAttack endgame short",
        ],
    ),
    // The bishop opens a check, and takes the queen it attacks.
    (
        Motif::DiscoveredAttack,
        [
            "0EdJt",
            "r1bqk2r/p1pp1ppp/2p5/8/1b6/2P1B3/P1P1QPPP/R3KB1R b KQkq - 0 9",
            "b4c3 e3d2 e8f8 d2c3",
            "advantage discoveredAttack discoveredCheck middlegame short",
        ],
    ),
];

#[test]
fn picks_tactics_for_the_engine_to_judge() {
    for (motif, puzzle) in TACTICS {
        let rows = format!("{HEADER}\n{}", row(puzzle));
        let mut groups = pick(rows.as_bytes(), |_| 100).unwrap();
        groups.retain(|group| !group.exercises.is_empty());
        let [group] = &groups[..] else {
            panic!("{puzzle:?} gives one exercise");
        };
        let [exercise] = &group.exercises[..] else {
            panic!("{puzzle:?} gives one exercise");
        };
        let [id, fen, moves, _] = puzzle;
        assert_eq!(group.motif, motif, "{id}");
        assert_eq!(exercise.to_string(), format!("{id},{fen},{moves}"));
        assert!(exercise.needs_engine, "{id}");
    }
}

#[test]
fn leaves_out_tactics_that_lichess_has_not_tagged() {
    for (_, [id, fen, moves, _]) in TACTICS {
        assert_eq!(picked(&row([id, fen, moves, "advantage short"])), []);
    }
}

#[test]
fn leaves_out_tactics_that_the_rules_do_not_confirm() {
    for puzzle in [
        // The forking rook is taken, and another piece takes back.
        [
            "01miF",
            "8/pp6/2q1r1kp/P4p2/2p2Q2/2P3P1/5P1K/3R4 b - - 5 35",
            "e6e4 d1d6 c6d6 f4d6",
            "advantage endgame fork short",
        ],
        // The first move takes a bishop, and nothing is pinned to a king.
        [
            "0Ahyx",
            "B7/8/6p1/4bbk1/8/5R1P/4PPK1/8 w - - 3 45",
            "a8e4 f5e4 g2g1 e4f3",
            "crushing endgame hangingPiece pin short",
        ],
        // The first move already takes a rook.
        [
            "0wHqq",
            "r3k2r/pppbqpQp/1b6/1B1p4/3Pn3/8/PP3PPP/RNB2RK1 b kq - 0 12",
            "d7b5 g7h8 e8d7 h8a8",
            "advantage hangingPiece middlegame short skewer",
        ],
        // The bishop behind the knight only gets a pawn.
        [
            "09Zcn",
            "r1b2rk1/ppq2ppp/3b1n2/3pn3/8/4PN1P/PP2BPPB/RN1Q1RK1 w - - 0 12",
            "b1c3 e5f3 e2f3 d6h2",
            "advantage discoveredAttack kingsideAttack opening short",
        ],
        // The king has left the square where the bishop ends up, so it takes nothing.
        [
            "7iQ7n",
            "2r5/p4p2/5k1p/3p1Pb1/3P4/1PPR2K1/P1B5/8 b - - 8 38",
            "f6f5 d3f3 f5e6 c2f5",
            "crushing discoveredCheck doubleCheck endgame master short",
        ],
        // The queen takes a queen, and the player only gets a rook for it.
        [
            "133RD",
            "2r3k1/p4qbp/6p1/5p2/2R1p3/1Q5P/PP3PP1/4R1K1 b - - 0 30",
            "f7c4 e1c1 c4b3 c1c8",
            "advantage endgame pin sacrifice short skewer",
        ],
    ] {
        assert_eq!(picked(&row(puzzle)), [], "{puzzle:?}");
    }
}

#[test]
fn leaves_out_puzzles_with_more_than_one_tactic() {
    // The knight opens a check from the queen, and also forks the queen and the king.
    let puzzle = [
        "0H2EI",
        "r5q1/pp4pk/2p3Np/5Q2/4r3/8/6PP/R6K b - - 3 28",
        "g8e6 g6f8 h7g8 f8e6",
        "crushing discoveredCheck doubleCheck endgame fork short",
    ];
    assert_eq!(picked(&row(puzzle)), []);
}

#[test]
fn leaves_out_tactics_where_the_player_could_mate() {
    // With the pawn on h7, the rook could mate on e8 instead of the fork.
    for (fen, reply, count) in [
        ("6k1/5pp1/7p/r2N4/2r5/8/8/4R2K b - - 0 30", "g7g6", 1),
        ("6k1/5ppp/8/r2N4/2r5/8/8/4R2K b - - 0 30", "h7h6", 0),
    ] {
        let moves = format!("a5a4 d5b6 {reply} b6c4");
        let rows = row(["made up", fen, &moves, "fork short"]);
        assert_eq!(picked(&rows).len(), count, "{fen}");
    }
}
