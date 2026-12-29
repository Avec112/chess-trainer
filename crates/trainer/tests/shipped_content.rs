mod common;

use std::{collections::HashMap, sync::LazyLock};

use common::trainer;
use trainer::{LearningCurve, Level, Opening, RegisterGroup};

/// Read once, since the tests ask for them hundreds of times.
static OPENINGS: LazyLock<HashMap<String, Opening>> = LazyLock::new(|| {
    let trainer = trainer();
    let openings = trainer.openings().unwrap().into_iter();
    openings
        .map(|summary| {
            let opening = trainer.opening(&summary.id).unwrap().clone();
            (summary.id, opening)
        })
        .collect()
});

fn opening(id: &str) -> &'static Opening {
    OPENINGS
        .get(id)
        .unwrap_or_else(|| panic!("{id} is not in the register"))
}

/// The name and moves of each Line.
fn lines(opening: &Opening) -> Vec<(&str, String)> {
    opening
        .lines
        .iter()
        .map(|line| {
            assert_eq!(line.path[0], 0, "a line starts at the starting position");
            let moves: Vec<_> = line.path[1..]
                .iter()
                .map(|&node| {
                    let last_move = opening.tree[node].position.last_move.as_ref();
                    last_move.unwrap().san.as_str()
                })
                .collect();
            (line.name.as_str(), moves.join(" "))
        })
        .collect()
}

fn assert_opening(
    group: RegisterGroup,
    id: &str,
    name: &str,
    eco: &str,
    expected: &[(&str, &str)],
) {
    let opening = opening(id);
    assert_eq!((opening.name.as_str(), opening.eco.as_str()), (name, eco));
    assert_eq!(opening.group, group);
    let expected: Vec<_> = expected
        .iter()
        .map(|&(name, moves)| (name, moves.to_owned()))
        .collect();
    assert_eq!(lines(opening), expected);
}

#[test]
fn the_italian_game_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "italian-game",
        "Italian Game",
        "C50",
        &[
            (
                "Giuoco Pianissimo",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d3 d6 O-O",
            ),
            (
                "Fried Liver Attack",
                "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 d5 exd5 Nxd5 Nxf7 Kxf7 Qf3+ Ke6 Nc3 Nb4 O-O c6 d4",
            ),
            (
                "Polerio Defense",
                "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 d5 exd5 Na5 Bb5+ c6 dxc6 bxc6 Be2",
            ),
            (
                "Philidor Defense",
                "e4 e5 Nf3 d6 d4 exd4 Nxd4 Nf6 Nc3 Be7 Be2 O-O O-O",
            ),
            (
                "Giuoco Pianissimo, with d5",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d3 d5 exd5 Nxd5 Qb3 Be6 Qxb7",
            ),
            (
                "Italian Game, with d6 and Bb4",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 d6 d4 exd4 cxd4 Bb4+ Nc3 Nf6 O-O Bxc3 bxc3 Nxe4 Re1",
            ),
            (
                "Italian Game, with d6 and Bb6",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 d6 d4 exd4 cxd4 Bb6 Nc3 Nf6 O-O O-O Bb3",
            ),
            (
                "Traxler Counterattack",
                "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 Bc5 Bxf7+ Ke7 Bb3 Rf8 O-O h6 Nf3",
            ),
            (
                "Italian Game, with Ng5 and Nxe4",
                "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 Nxe4 Bxf7+ Ke7 d4 h6 Nxe4 Kxf7 d5",
            ),
            (
                "Italian Game, with Ng5 and Qe7",
                "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 Qe7 Bxf7+ Kd8 Bb3 h6 Nf7+ Ke8 Nxh8",
            ),
            (
                "Italian Game, with h6",
                "e4 e5 Nf3 Nc6 Bc4 h6 d4 exd4 Nxd4 Nxd4 Qxd4 d6 O-O Nf6 e5 dxe5 Bxf7+ Kxf7 Qxd8",
            ),
            (
                "Italian Game, with h6 and d6",
                "e4 e5 Nf3 Nc6 Bc4 h6 d4 d6 dxe5 dxe5 Qxd8+ Nxd8 Nxe5",
            ),
            (
                "Italian Game, with d6 and Bg4",
                "e4 e5 Nf3 Nc6 Bc4 d6 d4 Bg4 h3 Bxf3 Qxf3 Nf6 d5 Ne7 Nc3",
            ),
            (
                "Blackburne Shilling Gambit",
                "e4 e5 Nf3 Nc6 Bc4 Nd4 Nxd4 exd4 O-O d6 c3 dxc3 Nxc3 Nf6 Qb3",
            ),
            (
                "Rousseau Gambit",
                "e4 e5 Nf3 Nc6 Bc4 f5 d4 fxe4 Nxe5 d5 Bb5 Qd6 O-O",
            ),
            (
                "Hungarian Defense",
                "e4 e5 Nf3 Nc6 Bc4 Be7 d4 exd4 Nxd4 Nf6 Nc3 O-O O-O",
            ),
            (
                "Philidor Defense, with Bg4",
                "e4 e5 Nf3 d6 d4 Bg4 dxe5 Bxf3 Qxf3 dxe5 Bc4 Nf6 Qb3 Qe7 Nc3",
            ),
            (
                "Philidor Defense, with Nc6",
                "e4 e5 Nf3 d6 d4 Nc6 Bc4 exd4 Nxd4 Nxd4 Qxd4 Nf6 Nc3 Be7 O-O",
            ),
            (
                "Petrov's Defense",
                "e4 e5 Nf3 Nf6 Nxe5 d6 Nf3 Nxe4 d4 d5 Bd3 Bd6 O-O O-O c4",
            ),
            (
                "Petrov's Defense, with Nxe4 and Nf6",
                "e4 e5 Nf3 Nf6 Nxe5 Nxe4 Qe2 Nf6 Nc6+ Be7 Nxd8",
            ),
            (
                "Petrov's Defense, with Nxe4 and d5",
                "e4 e5 Nf3 Nf6 Nxe5 Nxe4 Qe2 d5 d3 Qe7 dxe4 Qxe5 exd5 Qxe2+ Bxe2",
            ),
            (
                "Stafford Gambit",
                "e4 e5 Nf3 Nf6 Nxe5 Nc6 Nxc6 dxc6 d3 Bc5 Be2 h5 c3 Ng4 d4",
            ),
            (
                "Petrov's Defense, with Qe7",
                "e4 e5 Nf3 Nf6 Nxe5 Qe7 Nf3 Nxe4 Be2 d5 O-O",
            ),
            (
                "Busch-Gass Gambit, with Qh4",
                "e4 e5 Nf3 Bc5 Nxe5 Qh4 d4 Qxe4+ Be3 Bb6 Nd2",
            ),
            (
                "Busch-Gass Gambit, with Nf6",
                "e4 e5 Nf3 Bc5 Nxe5 Nf6 d4 Bb6 Nc3 d6 Nc4",
            ),
            (
                "Elephant Gambit",
                "e4 e5 Nf3 d5 exd5 e4 Qe2 Nf6 d3 Qxd5 Nc3 Bb4 Nd2 Bxc3 bxc3 O-O dxe4",
            ),
            (
                "Elephant Gambit, with Qxd5",
                "e4 e5 Nf3 d5 exd5 Qxd5 Nc3 Qe6 Bb5+ c6 Ba4 e4 O-O exf3 Re1",
            ),
            (
                "Greco Defense, with c6",
                "e4 e5 Nf3 Qf6 Nc3 c6 d4 exd4 Bg5 Qg6 Qxd4",
            ),
            (
                "Greco Defense, with Bc5",
                "e4 e5 Nf3 Qf6 Nc3 Bc5 Nd5 Qd6 d4 exd4 Bf4",
            ),
            (
                "Damiano Defense",
                "e4 e5 Nf3 f6 Nxe5 fxe5 Qh5+ g6 Qxe5+ Qe7 Qxh8",
            ),
            (
                "Gunderam Defense, with h6",
                "e4 e5 Nf3 Qe7 Bc4 h6 d4 exd4 O-O Qxe4 Re1",
            ),
            (
                "Gunderam Defense, with d6",
                "e4 e5 Nf3 Qe7 Bc4 d6 d4 exd4 O-O Nc6 Nxd4 Nf6 Nc3",
            ),
            (
                "King's Knight Opening, with Qh4",
                "e4 e5 Nf3 Qh4 Nxh4 Be7 Nf3 Nf6 Nc3",
            ),
        ],
    );
}

#[test]
fn the_other_replies_to_e4_have_their_lines() {
    assert_opening(
        RegisterGroup::White,
        "e4-other-replies",
        "Other Replies to 1. e4",
        "B00",
        &[
            (
                "Scandinavian Defense, with Qe6",
                "e4 d5 exd5 Qxd5 Nc3 Qe6+ Be2 Nc6 d4 Nf6 d5 Qf5 dxc6",
            ),
            (
                "Scandinavian Defense, with Qd8",
                "e4 d5 exd5 Qxd5 Nc3 Qd8 d4 Nf6 Nf3 Bg4 Be2",
            ),
            (
                "Scandinavian Defense, with Qe5",
                "e4 d5 exd5 Qxd5 Nc3 Qe5+ Be2 Bg4 d4 Bxe2 Ngxe2",
            ),
            (
                "Scandinavian Defense, with Qa5",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 d4 Nf6 Nf3 Bf5 Bc4",
            ),
            (
                "French Defense, Exchange",
                "e4 e6 d4 d5 exd5 exd5 Nf3 Nf6 Bd3 Bd6 O-O",
            ),
            (
                "Caro-Kann Defense, Exchange",
                "e4 c6 d4 d5 exd5 cxd5 Bd3 Nc6 c3 Nf6 Bf4 Bg4 Qb3 Qb6 Nd2 e6 Ngf3",
            ),
            (
                "Sicilian Defense, with Nc6",
                "e4 c5 Nf3 Nc6 d4 cxd4 Nxd4 e5 Nb5 d6 N1c3",
            ),
            (
                "Sicilian Defense, with d6",
                "e4 c5 Nf3 d6 d4 cxd4 Nxd4 Nf6 Nc3 a6 Be2",
            ),
            ("Pirc Defense", "e4 d6 d4 Nf6 Nc3 g6 Nf3 Bg7 Be2 O-O O-O"),
            (
                "Modern Defense, with Nd7",
                "e4 g6 d4 Bg7 Nc3 d6 Nf3 Nd7 Bc4 Ngf6 e5 dxe5 dxe5 Ng4 Bxf7+ Kxf7 Ng5+ Ke8 Ne6",
            ),
            (
                "Modern Defense, with e6",
                "e4 g6 d4 Bg7 Nc3 e6 Nf3 Ne7 Bd3 d5 O-O O-O Re1",
            ),
            (
                "Sicilian Defense, with e6 and Nc6",
                "e4 c5 Nf3 e6 d4 cxd4 Nxd4 Nc6 Nc3 a6 Be3 Qc7 Be2 Nf6 O-O",
            ),
            (
                "Sicilian Defense, with e6 and a6",
                "e4 c5 Nf3 e6 d4 cxd4 Nxd4 a6 Bd3 Qc7 O-O Nf6 Qe2",
            ),
            (
                "Sicilian Defense, with g6",
                "e4 c5 Nf3 g6 d4 cxd4 Nxd4 Bg7 Nc3 Nc6 Be3 Nf6 Bc4 O-O Bb3",
            ),
            (
                "Alekhine Defense",
                "e4 Nf6 e5 Nd5 d4 d6 Nf3 Bg4 Be2 dxe5 Nxe5 Bxe2 Qxe2",
            ),
            (
                "Alekhine Defense, with Ne4",
                "e4 Nf6 e5 Ne4 d3 Nc5 d4 Ne4 f3 Ng5 Bxg5",
            ),
            (
                "Nimzowitsch Defense, with d5",
                "e4 Nc6 d4 d5 e5 Bf5 Nf3 e6 Be2 Nge7 O-O",
            ),
            (
                "Nimzowitsch Defense, with e5",
                "e4 Nc6 d4 e5 d5 Nce7 Nf3 Ng6 h4 h5 Bg5",
            ),
            (
                "Scandinavian Defense, with Nf6",
                "e4 d5 exd5 Nf6 d4 Nxd5 Nf3 Bg4 Be2 e6 O-O Bd6 c4 Nf6 Nc3",
            ),
            (
                "Scandinavian Defense, with Nf6 and Bg4",
                "e4 d5 exd5 Nf6 d4 Bg4 f3 Bf5 g4 Bg6 c4 e6 Nc3",
            ),
            (
                "Owen's Defense",
                "e4 b6 d4 Bb7 Bd3 e6 Nf3 Nf6 Qe2 d5 e5 Nfd7 O-O",
            ),
            (
                "Owen's Defense, with g6",
                "e4 b6 d4 Bb7 Bd3 g6 Nf3 Bg7 O-O d6 Re1",
            ),
            (
                "French Defense, with Qxd5",
                "e4 e6 d4 d5 exd5 Qxd5 Nc3 Qd8 Nf3 Nf6 Bd3 Be7 O-O",
            ),
            (
                "French Defense, Exchange with Nc6",
                "e4 e6 d4 d5 exd5 exd5 Nf3 Nc6 Bb5 Bd7 O-O Nf6 Re1+",
            ),
            (
                "French Defense, Exchange with Bg4",
                "e4 e6 d4 d5 exd5 exd5 Nf3 Bg4 Bd3 Nf6 O-O Be7 h3 Bh5 Re1",
            ),
            (
                "Scandinavian Defense, with c6",
                "e4 d5 exd5 c6 dxc6 Nxc6 Nf3 e5 Bb5 Bd6 O-O Ne7 d4",
            ),
            (
                "Scandinavian Defense, with e6",
                "e4 d5 exd5 e6 dxe6 Bxe6 d4 Nf6 Nf3 Bd6 Be2 O-O O-O",
            ),
            (
                "Scandinavian Defense, with Qd6",
                "e4 d5 exd5 Qxd5 Nc3 Qd6 d4 Nf6 Nf3 Bg4 h3 Bh5 g4 Bg6 Ne5",
            ),
            (
                "Pirc Defense, with e5",
                "e4 d6 d4 Nf6 Nc3 e5 Nf3 Nbd7 Bc4 Be7 O-O O-O Re1",
            ),
            (
                "Caro-Kann Defense, with Nf6 and Bg4",
                "e4 c6 d4 d5 exd5 cxd5 Bd3 Nf6 c3 Bg4 Qb3 Qc7 h3 Bd7 Nf3",
            ),
            (
                "Caro-Kann Defense, with e6",
                "e4 c6 d4 d5 exd5 cxd5 Bd3 Nc6 c3 Nf6 Bf4 e6 Nf3 Bd6 Bxd6 Qxd6 O-O",
            ),
            (
                "Caro-Kann Defense, with e5",
                "e4 c6 d4 d5 exd5 cxd5 Bd3 Nc6 c3 e5 dxe5 Nxe5 Qe2 Qe7 Bb5+ Nc6 Be3",
            ),
            (
                "Caro-Kann Defense, with g6",
                "e4 c6 d4 d5 exd5 cxd5 Bd3 Nc6 c3 g6 Nf3 Bg7 O-O Nf6 Re1 O-O Bf4",
            ),
            (
                "Caro-Kann Defense, with Qxd5",
                "e4 c6 d4 d5 exd5 Qxd5 Nc3 Qd8 Nf3 Bg4 Be2 e6 O-O",
            ),
            (
                "Goldsmith Defense, with h4 and h3",
                "e4 h5 d4 h4 Nc3 h3 Nxh3 d6 Ng5",
            ),
            (
                "Goldsmith Defense, with h4 and e6",
                "e4 h5 d4 h4 Nc3 e6 Nf3 d6 h3 Be7 Bd3 Nc6 O-O",
            ),
            (
                "Goldsmith Defense, with d5",
                "e4 h5 d4 d5 exd5 Qxd5 Nc3 Qe6+ Be2 c6 Nf3 Nf6 Ng5",
            ),
        ],
    );
}

#[test]
fn the_ruy_lopez_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "ruy-lopez",
        "Ruy Lopez",
        "C60",
        &[
            (
                "Morphy Defense",
                "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6 O-O Be7 Re1 b5 Bb3",
            ),
            (
                "Berlin Defense",
                "e4 e5 Nf3 Nc6 Bb5 Nf6 O-O Nxe4 Re1 Nd6 Nxe5 Be7 Bf1",
            ),
            (
                "Steinitz Defense",
                "e4 e5 Nf3 Nc6 Bb5 d6 d4 Bd7 Nc3 exd4 Nxd4",
            ),
            (
                "Classical Defense, with Nf6",
                "e4 e5 Nf3 Nc6 Bb5 Bc5 c3 Nf6 d4 exd4 e5 Ne4 O-O d5 cxd4 Bb6 Nc3 O-O Be3",
            ),
            (
                "Classical Defense, with d6",
                "e4 e5 Nf3 Nc6 Bb5 Bc5 c3 d6 d4 exd4 cxd4 Bb4+ Kf1 Bd7 Qa4 a5 a3 Bc5 dxc5",
            ),
            (
                "Classical Defense, with a6",
                "e4 e5 Nf3 Nc6 Bb5 Bc5 c3 a6 Bxc6 dxc6 Nxe5 Qg5 O-O Qxe5 d4 Qd6 dxc5 Qxc5 Be3",
            ),
            (
                "Morphy Defense, with b5 and Bc5",
                "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 b5 Bb3 Nf6 O-O Bc5 a4 Bb7 d3 d6 Nc3 b4 Nd5",
            ),
            (
                "Morphy Defense, with b5 and Nxe4",
                "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 b5 Bb3 Nf6 O-O Nxe4 Re1 d5 Nc3 Be6 Nxe4 dxe4 Bxe6 fxe6 Rxe4",
            ),
            (
                "Morphy Defense, with b5 and an Early Bc5",
                "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 b5 Bb3 Bc5 c3 Nf6 d4 exd4 e5 Ng4 cxd4 Bb4+ Nc3 O-O h3 Nh6 O-O",
            ),
            (
                "Morphy Defense, with b5 and d6",
                "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 b5 Bb3 d6 c3 Nf6 O-O Be7 Re1 O-O h3",
            ),
            (
                "Steinitz Defense, with exd4 and Nxd4",
                "e4 e5 Nf3 Nc6 Bb5 d6 d4 exd4 Nxd4 Bd7 Nc3 Nxd4 Bxd7+ Qxd7 Qxd4 Nf6 Bg5 Be7 O-O-O",
            ),
            (
                "Steinitz Defense, with a6",
                "e4 e5 Nf3 Nc6 Bb5 d6 d4 a6 Bxc6+ bxc6 dxe5 Bg4 O-O Bxf3 Qxf3 dxe5 Qc3",
            ),
            (
                "Berlin Defense, with Bc5",
                "e4 e5 Nf3 Nc6 Bb5 Nf6 O-O Bc5 Nxe5 Nxe5 d4 Bxd4 Qxd4 Nc6 Bxc6 dxc6 Qxd8+ Kxd8 Nc3",
            ),
            (
                "Berlin Defense, with d6",
                "e4 e5 Nf3 Nc6 Bb5 Nf6 O-O d6 d4 Bd7 Nc3 exd4 Nxd4 Be7 Nxc6 Bxc6 Bxc6+ bxc6 Be3",
            ),
            (
                "Berlin Defense, with a6",
                "e4 e5 Nf3 Nc6 Bb5 Nf6 O-O a6 Bxc6 dxc6 Nxe5 Bd6 Nf3 O-O e5 Bg4 exd6 Qxd6 d3",
            ),
            (
                "Berlin Defense, with Nf6 and Nxe5",
                "e4 e5 Nf3 Nc6 Bb5 Nf6 O-O Nxe4 Re1 Nf6 Nxe5 Nxe5 d4 Be7 dxe5 Nd5 Qxd5 c6 Qf3 cxb5 Qg3 O-O Bh6 g6 Bxf8 Kxf8 Nc3",
            ),
            (
                "Berlin Defense, with Nxe4 and d5",
                "e4 e5 Nf3 Nc6 Bb5 Nf6 O-O Nxe4 Re1 d5 d3 Nf6 Nxe5 Bd7 Nxc6+ Be7 Nxd8 Rxd8 Bxd7+ Kxd7 Bg5",
            ),
            (
                "Bird's Defense",
                "e4 e5 Nf3 Nc6 Bb5 Nd4 Nxd4 exd4 O-O c6 Bc4 Nf6 Re1 d6 h3",
            ),
            (
                "Cozio Defense",
                "e4 e5 Nf3 Nc6 Bb5 Nge7 Nc3 a6 Bc4 h6 d4 exd4 Nxd4 Nxd4 Qxd4 d6 O-O",
            ),
            (
                "Ruy Lopez, with Qf6",
                "e4 e5 Nf3 Nc6 Bb5 Qf6 c3 Bc5 d4 exd4 e5 Qd8 cxd4 Bb4+ Nc3",
            ),
            (
                "Ruy Lopez, with f6",
                "e4 e5 Nf3 Nc6 Bb5 f6 d4 a6 Bc4 exd4 Nxd4 Nxd4 Qxd4 Ne7 Nc3",
            ),
            (
                "Ruy Lopez, with Bd6",
                "e4 e5 Nf3 Nc6 Bb5 Bd6 O-O Nf6 d4 Qe7 Re1 O-O c3",
            ),
            (
                "Schliemann Defense",
                "e4 e5 Nf3 Nc6 Bb5 f5 Nc3 fxe4 Nxe4 d5 Nxe5 dxe4 Nxc6 bxc6 Bxc6+ Bd7 Qh5+ Ke7 Qe5+ Be6 Bxa8 Qxa8 Qxc7+ Ke8 O-O",
            ),
            (
                "Morphy Defense, with b5 and Bb7",
                "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6 O-O b5 Bb3 Bb7 Re1 Bc5 c3 d6 d4 Bb6 Be3",
            ),
        ],
    );
}

#[test]
fn the_queens_gambit_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "queens-gambit",
        "Queen's Gambit",
        "D06",
        &[
            (
                "Queen's Gambit Declined",
                "d4 d5 c4 e6 Nc3 Nf6 Bg5 Be7 e3 O-O Nf3",
            ),
            (
                "Queen's Gambit Accepted",
                "d4 d5 c4 dxc4 e3 Nf6 Bxc4 e6 Nf3 c5 O-O",
            ),
            (
                "Queen's Gambit Accepted, with b5",
                "d4 d5 c4 dxc4 e3 b5 a4 c6 axb5 cxb5 Qf3 Nc6 Qxc6+",
            ),
            (
                "Slav Defense",
                "d4 d5 c4 c6 Nf3 Nf6 Nc3 dxc4 a4 Bf5 e3 e6 Bxc4",
            ),
            (
                "Queen's Gambit Accepted, with e6 and Bb4",
                "d4 d5 c4 dxc4 e3 e6 Bxc4 Nf6 Nf3 Bb4+ Bd2 Bxd2+ Nbxd2 O-O O-O",
            ),
            (
                "Queen's Gambit Accepted, with Nc6",
                "d4 d5 c4 dxc4 e3 Nc6 Bxc4 Nf6 Nf3 Bg4 Qb3 e6 Qxb7",
            ),
            (
                "Queen's Gambit Accepted, with Bf5",
                "d4 d5 c4 dxc4 e3 Bf5 Bxc4 e6 Nc3 Nf6 Nf3 Bb4 Qa4+ Nc6 Ne5",
            ),
            (
                "Queen's Gambit Accepted, with e5",
                "d4 d5 c4 dxc4 e3 e5 Bxc4 exd4 exd4 Nf6 Nf3 Bb4+ Nc3 O-O O-O Bg4 h3",
            ),
            (
                "Queen's Gambit Accepted, with Be6",
                "d4 d5 c4 dxc4 e3 Be6 Nc3 Nf6 Nf3 Nc6 Ng5 Bg4 f3 Bd7 Bxc4",
            ),
            (
                "Queen's Gambit Accepted, with b5 and Bd7",
                "d4 d5 c4 dxc4 e3 b5 a4 Bd7 axb5 Bxb5 Nc3 c6 b3 cxb3 Nxb5 cxb5 Bxb5+ Nd7 Qxb3",
            ),
            (
                "Marshall Defense",
                "d4 d5 c4 Nf6 cxd5 Nxd5 Nf3 e6 e4 Nf6 Nc3 Bb4 Bd3 O-O e5 Nd5 Bxh7+ Kxh7 Ng5+ Kg8 Qh5",
            ),
            (
                "Marshall Defense, with Nc6",
                "d4 d5 c4 Nf6 cxd5 Nxd5 Nf3 Nc6 e4 Nf6 Nc3 Bg4 d5 Ne5 Nxe5 Bxd1 Bb5+ c6 dxc6 a6 c7+ axb5 cxd8=Q+",
            ),
            (
                "Marshall Defense, with Qxd5 and Qd8",
                "d4 d5 c4 Nf6 cxd5 Qxd5 Nc3 Qd8 Nf3 Bg4 Ne5 Bh5 Qb3",
            ),
            (
                "Marshall Defense, with Qxd5 and Qa5",
                "d4 d5 c4 Nf6 cxd5 Qxd5 Nc3 Qa5 Bd2 Qb6 Nf3 Qxb2 Rb1 Qa3 Nb5 Qxa2 Nxc7+",
            ),
            (
                "Chigorin Defense, with e5",
                "d4 d5 c4 Nc6 cxd5 Qxd5 e3 e5 Nc3 Bb4 Bd2 Bxc3 bxc3 Nf6 c4 Qd6 d5",
            ),
            (
                "Chigorin Defense, with Nf6",
                "d4 d5 c4 Nc6 cxd5 Qxd5 e3 Nf6 Nc3 Qd8 Nf3 Bg4 d5",
            ),
            (
                "Baltic Defense",
                "d4 d5 c4 Bf5 cxd5 Qxd5 Nc3 Qd8 e4 Bg6 Qb3 e6 Qxb7",
            ),
            (
                "Albin Countergambit",
                "d4 d5 c4 e5 dxe5 d4 Nf3 Nc6 a3 Bg4 Nbd2 Nge7 h3 Bxf3 Nxf3",
            ),
            (
                "Symmetrical Defense",
                "d4 d5 c4 c5 cxd5 Qxd5 Nf3 cxd4 Nc3 Qd8 Qxd4 Qxd4 Nxd4",
            ),
            (
                "Queen's Gambit Declined, with Bb4",
                "d4 d5 c4 e6 Nc3 Bb4 e3 Nf6 Nf3 O-O Bd3 c5 O-O",
            ),
            (
                "Queen's Gambit Declined, with c6",
                "d4 d5 c4 e6 Nc3 c6 Nf3 Nf6 Bg5 Be7 e3 O-O Bd3 Nbd7 O-O",
            ),
            (
                "Queen's Gambit Declined, with dxc4",
                "d4 d5 c4 e6 Nc3 dxc4 e4 Bb4 Bxc4 Bxc3+ bxc3 Nf6 e5 Nd5 Qg4",
            ),
            (
                "Tarrasch Defense",
                "d4 d5 c4 e6 Nc3 c5 cxd5 exd5 Nf3 Nf6 Bg5 Be7 dxc5 O-O e3",
            ),
            (
                "Queen's Gambit Declined, with Bg5 and Bb4",
                "d4 d5 c4 e6 Nc3 Nf6 Bg5 Bb4 e3 h6 Bh4 g5 Bg3 Ne4 Ne2",
            ),
            (
                "Cambridge Springs Defense",
                "d4 d5 c4 e6 Nc3 Nf6 Bg5 Nbd7 e3 c6 Nf3 Qa5 Nd2 Bb4 Qc2",
            ),
            (
                "Slav Defense, with e6",
                "d4 d5 c4 c6 Nf3 e6 Nc3 Nf6 Bg5 h6 Bxf6 Qxf6 e3 Nd7 Bd3 dxc4 Bxc4",
            ),
            (
                "Slav Defense, with Bf5",
                "d4 d5 c4 c6 Nf3 Bf5 cxd5 cxd5 Qb3 Qd7 Ne5 Qc8 Nc3",
            ),
            (
                "Slav Defense, with Bg4",
                "d4 d5 c4 c6 Nf3 Bg4 Ne5 Bh5 Qb3 Qc7 cxd5",
            ),
            (
                "Slav Defense, with Nf6 and Bf5",
                "d4 d5 c4 c6 Nf3 Nf6 Nc3 Bf5 cxd5 cxd5 Qb3 Qb6 Nxd5 Qxb3 Nxf6+ exf6 axb3",
            ),
            (
                "Slav Defense, with Nf6 and Bg4",
                "d4 d5 c4 c6 Nf3 Nf6 Nc3 Bg4 Ne5 Bf5 cxd5 cxd5 Qb3",
            ),
        ],
    );
}

#[test]
fn the_london_system_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "london-system",
        "London System",
        "A48",
        &[
            (
                "London System, with c5",
                "d4 d5 Bf4 Nf6 e3 c5 c3 Nc6 Nd2 e6 Ngf3 Bd6 Bg3 O-O Bd3",
            ),
            (
                "London System, with e6",
                "d4 d5 Bf4 Nf6 e3 e6 Nf3 Bd6 Bg3 O-O Bd3",
            ),
            (
                "London System, with g6",
                "d4 Nf6 Bf4 g6 e3 Bg7 Nf3 O-O Be2 d6 O-O",
            ),
            (
                "London System, with Nc6 and Bg4",
                "d4 d5 Bf4 Nc6 e3 Nf6 Nf3 Bg4 h3 Bh5 Nbd2 e6 c3 Bd6 Bxd6 Qxd6 Be2 O-O O-O",
            ),
            (
                "London System, with Nf6 and Nc6",
                "d4 d5 Bf4 Nf6 e3 Nc6 Nf3 e6 Nbd2 Bd6 Bg3 O-O Bd3 Re8 Ne5 Nd7 f4",
            ),
            (
                "London System, with Nc6 and Bf5",
                "d4 d5 Bf4 Nc6 e3 Bf5 Bd3 Bxd3 Qxd3 e6 Nf3 Bd6 Bg3 Nf6 Nbd2 O-O O-O",
            ),
            (
                "London System, with Nc6 and e6",
                "d4 d5 Bf4 Nc6 e3 e6 Nf3 Bd6 Bg3 Bxg3 hxg3 Nf6 Nbd2 O-O Ne5 Nxe5 dxe5 Nd7 f4",
            ),
            (
                "London System, with e6 and Bd6",
                "d4 d5 Bf4 e6 e3 Bd6 Bg3 Bxg3 hxg3 Nf6 Nf3 O-O Bd3 h6 Nbd2 Nbd7 Ne5 c5 c3",
            ),
            (
                "London System, with e6 and Qb6",
                "d4 e6 Bf4 d5 e3 c5 c3 Nc6 Nd2 Qb6 Qb3 Qxb3 axb3 cxd4 exd4 Nf6 b4",
            ),
            (
                "London System, with Bf5 and Qb6",
                "d4 d5 Bf4 Bf5 e3 e6 c4 c6 Qb3 Qb6 c5 Qxb3 axb3 Bxb1 Rxb1 Nd7 b4",
            ),
            (
                "London System, with Bf5 and Bg6",
                "d4 d5 Bf4 Bf5 e3 Nf6 Bd3 Bg6 Nf3 e6 O-O Bd6 Bxd6 Qxd6 Nbd2",
            ),
            (
                "London System, with Nf6 and Bf5",
                "d4 d5 Bf4 Nf6 e3 Bf5 Bd3 Bxd3 cxd3 e6 Nc3 c5 Nf3 Nc6 O-O",
            ),
            (
                "London System, with g6 and e5",
                "d4 g6 Bf4 Bg7 e3 d6 Nf3 Nd7 h3 e5 Bh2 exd4 exd4 Ngf6 Be2 O-O O-O",
            ),
            (
                "London System, with d6 and Qb6",
                "d4 d6 Bf4 Nf6 Nf3 g6 h3 Bg7 e3 O-O Be2 c5 O-O Qb6 Qc1 Nc6 c3",
            ),
            (
                "London System, with d6 and Nbd7",
                "d4 Nf6 Bf4 d6 Nf3 g6 h3 Bg7 e3 O-O Be2 Nbd7 O-O Re8 c3 e5 dxe5 dxe5 Nxe5 Nxe5 Qxd8 Rxd8 Bxe5",
            ),
            (
                "London System, with c6 and Bf5",
                "d4 c6 Bf4 d5 e3 Bf5 c4 e6 Qb3 b6 cxd5 exd5 Nf3 Nf6 Nc3 Bd6 Bxd6 Qxd6 Be2 O-O O-O",
            ),
            (
                "London System, with c6 and Bg4",
                "d4 d5 Bf4 c6 e3 Nf6 Nf3 Bg4 h3 Bxf3 Qxf3 e6 Nd2 Bd6 Bxd6 Qxd6 O-O-O",
            ),
            (
                "London System, with early c5",
                "d4 d5 Bf4 c5 e3 Nc6 c3 Bf5 Nf3 e6 Nbd2 Bd6 Bxd6 Qxd6 Be2 Nf6 O-O",
            ),
            (
                "London System, with c5 and Qb6",
                "d4 Nf6 Bf4 d5 e3 c5 c3 Nc6 Nd2 Qb6 Qb3 c4 Qc2 g6 e4 dxe4 Nxc4 Qd8 Rd1",
            ),
            (
                "London System, with e6 and c5",
                "d4 Nf6 Bf4 e6 e3 d5 Nf3 c5 c3 Nc6 Nbd2 Bd6 Bg3 O-O Bd3",
            ),
            (
                "London System, against the Dutch",
                "d4 f5 Bf4 Nf6 e3 e6 Nf3 b6 Be2 Bb7 h3 Be7 O-O",
            ),
            (
                "London System, with e6 and Be7",
                "d4 d5 Bf4 e6 e3 Nf6 Nf3 Be7 Bd3 O-O O-O Nbd7 Nbd2 c5 c3 c4 Bc2 b5 Ne5",
            ),
            (
                "London System, with b6",
                "d4 b6 Bf4 Bb7 e3 e6 Nf3 Nf6 Bd3 Be7 h3 O-O O-O c5 c3",
            ),
            (
                "London System, with Bf5 and exf5",
                "d4 d5 Bf4 Bf5 e3 Nc6 Bd3 e6 Bxf5 exf5 Nf3 Nf6 O-O Bd6 Bxd6 Qxd6 c3",
            ),
            (
                "London System, with Nc6 and f6",
                "d4 d5 Bf4 Nc6 e3 f6 Nf3 e5 dxe5 fxe5 Nxe5 Nxe5 Bxe5",
            ),
            (
                "London System, with Nc6 and Bb5",
                "d4 d5 Bf4 Nc6 e3 Nf6 Nf3 Bf5 Bb5 e6 Ne5 Bd6 Nxc6 bxc6 Bxc6+ Ke7 Bxa8 Qxa8 Bxd6+ cxd6 O-O",
            ),
            (
                "London System, with early f6",
                "d4 d5 Bf4 f6 e3 e5 dxe5 fxe5 Qh5+ g6 Qxe5+ Qe7 Qxh8",
            ),
            (
                "London System, with Nc6 and a6",
                "d4 d5 Bf4 Nc6 e3 a6 Nf3 Nf6 Nbd2 Bf5 c3 e6 Be2 Bd6 Bg3 O-O O-O",
            ),
            (
                "London System, with Bd6 and c4",
                "d4 d5 Bf4 e6 e3 Bd6 Bg3 Nf6 Nf3 O-O Bd3 c5 c3 c4 Bc2 b5 Nbd2 Nc6 e4 dxe4 Nxe4 Nxe4 Bxe4 Bb7 O-O",
            ),
            (
                "London System, with Bf5 and c6",
                "d4 d5 Bf4 Bf5 e3 e6 c4 Nf6 Nc3 c6 Qb3 Qb6 c5 Qxb3 axb3 Nbd7 b4 Be7 b5",
            ),
            (
                "London System, with Bf5 and dxc4",
                "d4 d5 Bf4 Bf5 e3 e6 c4 dxc4 Bxc4 Bd6 Bxd6 Qxd6 Nf3 Nf6 O-O O-O Qb3",
            ),
        ],
    );
}

#[test]
fn the_kings_pawn_game_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsE4,
        "kings-pawn-game",
        "King's Pawn Game (1...e5)",
        "C20",
        &[
            (
                "Giuoco Pianissimo",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d3 d6 O-O O-O",
            ),
            (
                "Ruy Lopez",
                "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6 O-O Be7 Re1 b5 Bb3 O-O",
            ),
            (
                "Scholar's Mate Defense",
                "e4 e5 Qh5 Nc6 Bc4 g6 Qf3 Nf6 c3 Bg7",
            ),
            (
                "King's Gambit Accepted",
                "e4 e5 f4 exf4 Nf3 d5 exd5 Nf6 Bc4 Nxd5",
            ),
            (
                "Giuoco Pianissimo, with O-O",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 O-O Nf6 d3 d6 h3 O-O Nc3 Na5",
            ),
            (
                "Giuoco Pianissimo, with Nc3",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 Nc3 Nf6 d3 d6 Bg5 h6 Bxf6 Qxf6 Nd5 Qd8 c3 O-O",
            ),
            (
                "Giuoco Pianissimo, with d3 and Bg5",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 d3 Nf6 Bg5 h6 Bh4 d6 h3 g5 Bg3 Qe7",
            ),
            (
                "Giuoco Pianissimo, with d3 and Ng5",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 d3 Nf6 Ng5 O-O Nxf7 Rxf7 Bxf7+ Kxf7 O-O d5",
            ),
            (
                "Italian Game, with d4",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d4 exd4 cxd4 Bb4+ Bd2 Bxd2+ Nbxd2 d5 exd5 Nxd5 O-O O-O",
            ),
            (
                "Italian Game, with d4 and e5",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d4 exd4 e5 d5 Bb5 Ne4 cxd4 Bb6 O-O O-O",
            ),
            (
                "Italian Gambit, with Ng5",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 d4 exd4 Ng5 Nh6 Nxf7 Nxf7 Bxf7+ Kxf7 Qh5+ g6 Qxc5 d5",
            ),
            (
                "Evans Gambit",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 b4 Bxb4 c3 Ba5 d4 exd4 O-O Nge7 cxd4 d5 exd5 Nxd5",
            ),
            (
                "Italian Game, with an Early Ng5",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 Ng5 Qxg5 d4 Qxg2 Rf1 Qxe4+",
            ),
            (
                "Ruy Lopez Exchange, with Nxe5",
                "e4 e5 Nf3 Nc6 Bb5 a6 Bxc6 dxc6 Nxe5 Qd4 Nf3 Qxe4+ Qe2 Qxe2+ Kxe2 Bf5",
            ),
            (
                "Ruy Lopez Exchange, with O-O",
                "e4 e5 Nf3 Nc6 Bb5 a6 Bxc6 dxc6 O-O Bg4 h3 h5 d3 Qf6 Nbd2 Ne7",
            ),
            (
                "Scotch Game, with Nxc6 and Qf3",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Nxc6 Qf6 Qf3 Qxf3 gxf3 bxc6 Be3 Bxe3 fxe3 Nf6",
            ),
            (
                "Scotch Game, with Nxc6 and Be3",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Nxc6 Qf6 Be3 Bxe3 fxe3 dxc6 Nc3 Qh4+ g3 Qe7",
            ),
            (
                "Scotch Game, with Nxc6 and f3",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Nxc6 Qf6 f3 bxc6 Nc3 Ne7",
            ),
            (
                "Scotch Game, with Be3",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Be3 Qf6 c3 Nge7 Bc4 Ne5 Be2 Qg6 O-O d6",
            ),
            (
                "Scotch Gambit",
                "e4 e5 Nf3 Nc6 d4 exd4 Bc4 Bc5 c3 Nf6 cxd4 Bb4+ Nc3 Nxe4 O-O Bxc3 bxc3 d5",
            ),
            (
                "Scotch Game, with an Early Ng5",
                "e4 e5 Nf3 Nc6 d4 exd4 Ng5 Be7 Nxf7 Kxf7 Bc4+ d5 Bxd5+ Ke8 O-O Nf6",
            ),
            (
                "Four Knights, with Bc4 and Bxd5",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 Bc4 Nxe4 Nxe4 d5 Bxd5 Qxd5 Nc3 Qa5 O-O Bg4 h3 Bh5",
            ),
            (
                "Scotch Four Knights",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 exd4 Nxd4 Bb4 Nxc6 bxc6 Bd3 d5 exd5 cxd5 O-O O-O",
            ),
            (
                "Four Knights, with Bb5 and Bxc6",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 Bb5 Bb4 Bxc6 dxc6 Nxe5 Nxe4 Nxe4 Qd4 O-O Qxe5",
            ),
            (
                "Four Knights, with d3",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d3 Bb4 Bd2 O-O Be2 d5",
            ),
            (
                "Ponziani Opening",
                "e4 e5 Nf3 Nc6 c3 Nf6 d4 exd4 e5 Nd5 cxd4 d6 Bb5 a6",
            ),
            (
                "King's Pawn Game, with Nf3 and d3",
                "e4 e5 Nf3 Nc6 d3 Nf6 Be2 d5 exd5 Nxd5 O-O Be7 Nc3 Nxc3 bxc3 O-O",
            ),
            (
                "Bishop's Opening, with Nf3",
                "e4 e5 Bc4 Nc6 Nf3 Bc5 O-O Nf6 d3 d6 c3 O-O",
            ),
            (
                "Bishop's Opening, with d3",
                "e4 e5 Bc4 Nc6 d3 Bc5 Nf3 Nf6 O-O d6 c3 O-O",
            ),
            (
                "Bishop's Opening, with Qf3",
                "e4 e5 Bc4 Nc6 Qf3 Nf6 Ne2 Bc5 d3 d6 Nbc3 Na5 Bb3 Nxb3 axb3 c6",
            ),
            (
                "Bishop's Opening, with Qh5",
                "e4 e5 Bc4 Nc6 Qh5 g6 Qf3 Nf6 d3 Nd4 Qd1 d5 exd5 Nxd5",
            ),
            (
                "Bishop's Opening, with Nc3",
                "e4 e5 Bc4 Nc6 Nc3 Nf6 d3 Na5 Bb3 Nxb3 axb3 d5 exd5 Nxd5",
            ),
            (
                "Bishop's Opening, with c3",
                "e4 e5 Bc4 Nc6 c3 Nf6 d3 d5 exd5 Nxd5 Nf3 Nb6 Bb5 Bd6 O-O O-O",
            ),
            (
                "Vienna Gambit, with Qf3",
                "e4 e5 Nc3 Nf6 f4 d5 fxe5 Nxe4 Qf3 Nc6 Bb5 Nxc3 bxc3 Qh4+ g3 Qe4+ Qxe4 dxe4",
            ),
            (
                "Vienna Gambit, with Nf3",
                "e4 e5 Nc3 Nf6 f4 d5 fxe5 Nxe4 Nf3 Be7 d4 O-O Bd3 f5",
            ),
            (
                "Vienna Gambit, with Nxe4",
                "e4 e5 Nc3 Nf6 f4 d5 fxe5 Nxe4 Nxe4 dxe4 d4 exd3 Bxd3 Nc6 Nf3 Bc5",
            ),
            (
                "Vienna Game, with Bc4",
                "e4 e5 Nc3 Nf6 Bc4 Nc6 d3 Na5 Nf3 Nxc4 dxc4 Bb4",
            ),
            (
                "Vienna Game, with Nf3",
                "e4 e5 Nc3 Nf6 Nf3 Nc6 Bc4 Nxe4 Nxe4 d5 Bd3 dxe4 Bxe4 Bd6 O-O O-O",
            ),
            (
                "Center Game, with Qe3",
                "e4 e5 d4 exd4 Qxd4 Nc6 Qe3 Nf6 Nc3 Bb4 Bd2 O-O O-O-O Re8",
            ),
            (
                "Center Game, with Qd1",
                "e4 e5 d4 exd4 Qxd4 Nc6 Qd1 Nf6 Nc3 Bb4 Bd2 O-O Bd3 d5 exd5 Nxd5 Nxd5 Qxd5 Bxb4 Nxb4",
            ),
            (
                "Danish Gambit",
                "e4 e5 d4 exd4 c3 d5 exd5 Qxd5 cxd4 Nc6 Nf3 Bg4 Be2 Bb4+ Nc3 Bxf3 Bxf3 Qc4",
            ),
            (
                "Center Game, with Nf3",
                "e4 e5 d4 exd4 Nf3 Nc6 Nxd4 Bc5 Be3 Qf6 c3 Nge7 Bc4 Ne5 Be2 Qg6 O-O d6",
            ),
            (
                "King's Pawn Game, with d3",
                "e4 e5 d3 Nf6 Nf3 Nc6 Be2 d5 exd5 Nxd5 O-O Be7 h3 O-O",
            ),
            (
                "King's Gambit Accepted, with e5",
                "e4 e5 f4 exf4 Nf3 d5 e5 g5 d4 g4 Ng1 Qh4+",
            ),
            (
                "King's Pawn Game, with Qf3",
                "e4 e5 Qf3 Nc6 Bc4 Nf6 Ne2 Bc5 c3 d6 d3 Be6 Bxe6 fxe6 O-O O-O",
            ),
            (
                "Italian Game, with O-O and Nc3",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 O-O Nf6 Nc3 d6 d3 Na5 Bb3 Nxb3 axb3 O-O",
            ),
            (
                "Italian Game, with d4 and Nc3",
                "e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d4 exd4 cxd4 Bb4+ Nc3 Nxe4 O-O Bxc3 bxc3 d5",
            ),
        ],
    );
}

#[test]
fn the_scandinavian_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsE4,
        "scandinavian-defense",
        "Scandinavian Defense",
        "B01",
        &[
            (
                "Scandinavian Defense, Main Line",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 Nf3 Nf6 d4 c6 Bc4 Bf5",
            ),
            (
                "Scandinavian Defense, with Nf3",
                "e4 d5 exd5 Qxd5 Nf3 Bg4 Be2 Nc6 O-O O-O-O h3 Bh5 Nc3 Qd7 d3 Nf6",
            ),
            (
                "Scandinavian Defense, with e5",
                "e4 d5 e5 Bf5 d4 e6 Nf3 c5 c3 Nc6",
            ),
            (
                "Scandinavian Defense, with Bd2 and Bc4",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 d4 Nf6 Bd2 c6 Nf3 Bf5 Bc4 Nbd7 Qe2 Qc7 O-O e6",
            ),
            (
                "Scandinavian Defense, with Bd2 and Ne4",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 d4 Nf6 Bd2 c6 Ne4 Qc7 Nxf6+ exf6 Nf3 Bd6 Be2 O-O",
            ),
            (
                "Scandinavian Defense, with Nf3 and Bc4",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 Nf3 Nf6 Bc4 Bf5 O-O e6 d3 c6 Bd2 Qc7 Qe2 Bd6",
            ),
            (
                "Scandinavian Defense, with Nf3 and d3",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 Nf3 Nf6 d3 c6 Bd2 Bf5 Be2 Qc7 O-O e6",
            ),
            (
                "Scandinavian Defense, with Nf3 and Be2",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 Nf3 Nf6 Be2 c6 O-O Bf5 d4 e6 Bd2 Qc7",
            ),
            (
                "Scandinavian Defense, with Bc4 and d3",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 Bc4 Nf6 d3 c6 Bd2 Qc7 Qe2 Bf5 Nf3 e6 O-O Bd6",
            ),
            (
                "Scandinavian Defense, with d3 and Ne4",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 d3 Nf6 Bd2 c6 Ne4 Qc7 Nxf6+ exf6 Nf3 Bd6 Be2 O-O",
            ),
            (
                "Scandinavian Defense, with b4 and Nb5",
                "e4 d5 exd5 Qxd5 Nc3 Qa5 b4 Qxb4 Nb5 Qa5 Bc4 Nf6 Nf3 a6 Nbd4 c5 Nb3 Qc7",
            ),
            (
                "Scandinavian Defense, with Nf3 and c3",
                "e4 d5 exd5 Qxd5 Nf3 Bg4 Be2 Nc6 O-O O-O-O c3 e5 d4 exd4 cxd4 Bxf3 Bxf3 Qxd4",
            ),
            (
                "Scandinavian Defense, with Nf3 and d3 after Bg4",
                "e4 d5 exd5 Qxd5 Nf3 Bg4 Be2 Nc6 O-O O-O-O d3 e5 h3 Bf5 Nc3 Qd7",
            ),
            (
                "Scandinavian Defense, with Nf3, Be2 and Nc3",
                "e4 d5 exd5 Qxd5 Nf3 Bg4 Be2 Nc6 Nc3 Qd7 O-O O-O-O d3 e5",
            ),
            (
                "Scandinavian Defense, with Nf3 and Nc3",
                "e4 d5 exd5 Qxd5 Nf3 Bg4 Nc3 Qe6+ Be2 Bxf3 gxf3 Nc6 d4 O-O-O Be3 Nf6",
            ),
            (
                "Scandinavian Defense, with d4 and c3",
                "e4 d5 exd5 Qxd5 d4 Nc6 Nf3 Bg4 Be2 O-O-O c3 e5 O-O exd4 cxd4 Bxf3 Bxf3 Qxd4",
            ),
            (
                "Scandinavian Defense, with d4, Nf3 and Nc3",
                "e4 d5 exd5 Qxd5 d4 Nc6 Nf3 Bg4 Nc3 Qh5 Be2 O-O-O Be3 e5",
            ),
            (
                "Scandinavian Defense, with d4 and Be3",
                "e4 d5 exd5 Qxd5 d4 Nc6 Be3 e5 c4 Qa5+ Bd2 Bb4 d5 Nd4",
            ),
            (
                "Scandinavian Defense, with d4 and Nc3",
                "e4 d5 exd5 Qxd5 d4 Nc6 Nc3 Qxd4 Qxd4 Nxd4 Bd3 Nf6 Be3 Nc6 Nf3 Bg4",
            ),
            (
                "Scandinavian Defense, with c4 and Qe2",
                "e4 d5 exd5 Qxd5 c4 Qe4+ Qe2 Qxe2+ Bxe2 Nc6 Nf3 e5 d3 Bf5 O-O O-O-O",
            ),
            (
                "Scandinavian Defense, with c4 and Be2",
                "e4 d5 exd5 Qxd5 c4 Qe4+ Be2 Qxg2 Bf3 Qg6 Nc3 Nc6 Nge2 Ne5",
            ),
            (
                "Scandinavian Defense, with Qf3 on move 3",
                "e4 d5 exd5 Qxd5 Qf3 Nf6 Qxd5 Nxd5 Bc4 Nb6 Bb3 Nc6 Nf3 Bf5 d3 e6",
            ),
            (
                "Scandinavian Defense, with e5 and Bd3",
                "e4 d5 e5 Bf5 d4 e6 Bd3 Bxd3 Qxd3 c5 c3 Nc6 Nf3 Nge7 O-O Nf5",
            ),
            (
                "Scandinavian Defense, with e5, Bb5+ and O-O",
                "e4 d5 e5 Bf5 d4 e6 Nf3 c5 Bb5+ Nc6 O-O Rc8 c3 a6 Bxc6+ Rxc6",
            ),
            (
                "Scandinavian Defense, with e5 and f4",
                "e4 d5 e5 Bf5 f4 e6 Nf3 c5 d3 Nc6 Be2 Nh6 O-O Be7",
            ),
            (
                "Scandinavian Defense, with e5, Nf3 and c3",
                "e4 d5 e5 Bf5 Nf3 e6 d4 c5 c3 Nc6 Bb5 Qb6 Bxc6+ bxc6",
            ),
            (
                "Tennison Gambit, with Qe2 and Ngxe4",
                "e4 d5 Nf3 dxe4 Ng5 Bf5 Nc3 Nf6 Qe2 Nc6 Ngxe4 Nd4 Qd3 e5",
            ),
            (
                "Tennison Gambit, with Bc4",
                "e4 d5 Nf3 dxe4 Ng5 Bf5 Bc4 e6 Nc3 Qxg5 d4 Qg6",
            ),
            (
                "Tennison Gambit, with d3 and Qxd3",
                "e4 d5 Nf3 dxe4 Ng5 Bf5 d3 exd3 Bxd3 Bxd3 Qxd3 Qxd3 cxd3 Nc6",
            ),
            (
                "Tennison Gambit, with Ne5 and O-O",
                "e4 d5 Nf3 dxe4 Ne5 Nf6 Bc4 e6 O-O Qd4 Bb5+ c6 Re1 Qxe5",
            ),
            (
                "Scandinavian Defense, with Nc3, d3 and f4",
                "e4 d5 Nc3 d4 Nce2 e5 d3 c5 f4 Nc6 Nf3 exf4 Bxf4 Nf6",
            ),
            (
                "Scandinavian Defense, with Nc3 and Ng3",
                "e4 d5 Nc3 d4 Nce2 e5 Ng3 Be6 Nf3 Nc6 Bb5 f6 O-O Ne7",
            ),
            (
                "Scandinavian Defense, with Nc3, Nd5 and Nf3",
                "e4 d5 Nc3 d4 Nd5 e5 Nf3 c6 Nxe5 cxd5 exd5 Qxd5",
            ),
            (
                "Scandinavian Defense, with Nc3 and Nb5",
                "e4 d5 Nc3 d4 Nb5 a6 Na3 e5 Nf3 Nc6 d3 Bxa3 bxa3 Nf6",
            ),
            (
                "Blackmar-Diemer Gambit, with Bd3",
                "e4 d5 d4 dxe4 Nc3 Nf6 f3 exf3 Nxf3 Bf5 Bd3 Bxd3 Qxd3 e6 O-O c6",
            ),
            (
                "Scandinavian Defense, with d3 and dxe4",
                "e4 d5 d3 dxe4 dxe4 Qxd1+ Kxd1 Nf6 Nc3 e5 Nf3 Nc6 Bg5 Be6",
            ),
            (
                "Scandinavian Defense, with f3 and Bc4",
                "e4 d5 f3 dxe4 fxe4 e5 Nf3 Nc6 Bc4 Nf6 Nc3 Bc5 d3 O-O",
            ),
        ],
    );
}

#[test]
fn the_caro_kann_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsE4,
        "caro-kann-defense",
        "Caro-Kann Defense",
        "B10",
        &[
            ("Advance Variation", "e4 c6 d4 d5 e5 Bf5 Nf3 e6 Be2 c5"),
            (
                "Exchange Variation",
                "e4 c6 d4 d5 exd5 cxd5 Bd3 Nc6 c3 Nf6 Bf4 Bg4",
            ),
            (
                "Classical Variation",
                "e4 c6 d4 d5 Nc3 dxe4 Nxe4 Bf5 Ng3 Bg6 h4 h6 h5 Bh7",
            ),
            (
                "Nf3, with exd5",
                "e4 c6 Nf3 d5 exd5 cxd5 d4 Nc6 Bb5 a6 Ba4 b5 Bb3 Bg4 O-O e6",
            ),
            (
                "Nf3, with e5",
                "e4 c6 Nf3 d5 e5 Bg4 d4 e6 Be2 c5 c3 Nc6 O-O cxd4 cxd4 Nge7 Nc3 Nf5",
            ),
            (
                "Bc4, with Bb3",
                "e4 c6 Bc4 d5 exd5 cxd5 Bb3 Nf6 d4 Bg4 f3 Bf5 Nc3 e6",
            ),
            (
                "Bc4, with Bb5+",
                "e4 c6 Bc4 d5 exd5 cxd5 Bb5+ Bd7 Bxd7+ Nxd7 Nf3 Ngf6 O-O e6 d4 Bd6",
            ),
            (
                "Nc3, with exd5",
                "e4 c6 Nc3 d5 exd5 cxd5 d4 Nc6 Nf3 Bg4 Be2 e6 O-O Nf6 h3 Bf5",
            ),
            (
                "Classical Variation, with Nc3 First",
                "e4 c6 Nc3 d5 d4 dxe4 Nxe4 Bf5 Ng3 Bg6 Nf3 Nd7 Bd3 e6 Bxg6 hxg6 O-O Ngf6",
            ),
            (
                "Two Knights, with exd5",
                "e4 c6 Nf3 d5 Nc3 Bg4 h3 Bxf3 Qxf3 e6 exd5 cxd5 Bb5+ Nc6 d4 Nf6",
            ),
            (
                "Advance Variation, with Bd3",
                "e4 c6 d4 d5 e5 Bf5 Bd3 Bxd3 Qxd3 e6 Nf3 c5 c3 Nc6 O-O cxd4 cxd4 Nge7 Nc3 Nf5",
            ),
            ("f4 Variation", "e4 c6 f4 d5 e5 Bf5 Nf3 e6 d4 c5 c3 Nc6"),
            (
                "Exchange Variation, with Nc3 and Bb5",
                "e4 c6 d4 d5 exd5 cxd5 Nc3 Nc6 Bb5 Nf6 Nf3 Bg4 h3 Bxf3 Qxf3 e6",
            ),
            (
                "Exchange Variation, with Nf3 and Bd3",
                "e4 c6 d4 d5 exd5 cxd5 Nf3 Nc6 Bd3 Bg4 c3 Qc7 h3 Bh5 O-O e6",
            ),
            (
                "d3 Variation",
                "e4 c6 d3 d5 exd5 cxd5 Nf3 Nc6 Be2 e5 O-O Bd6",
            ),
            (
                "Two Knights, with d3",
                "e4 c6 Nc3 d5 Nf3 Bg4 h3 Bxf3 Qxf3 e6 d3 Nf6 Bg5 Be7",
            ),
            (
                "Early Qf3",
                "e4 c6 Qf3 d5 exd5 cxd5 Bb5+ Nc6 Bxc6+ bxc6 Ne2 e5",
            ),
            (
                "Early e5",
                "e4 c6 e5 d5 exd6 exd6 d4 d5 Nf3 Bd6 Bd3 Ne7 O-O O-O",
            ),
            (
                "Accelerated Panov Attack",
                "e4 c6 c4 d5 cxd5 cxd5 exd5 Nf6 Nc3 Nxd5 Bc4 Nb6 Bb3 Nc6 Nf3 Bf5 d4 e6 O-O Be7",
            ),
            (
                "Panov Attack",
                "e4 c6 d4 d5 exd5 cxd5 c4 Nf6 Nc3 e6 Nf3 Bb4 cxd5 Nxd5 Bd2 Nc6 Bd3 O-O",
            ),
            (
                "Advance Variation, with Nc3",
                "e4 c6 d4 d5 e5 Bf5 Nc3 e6 Nf3 c5 dxc5 Bxc5 Bd3 Ne7 O-O Nbc6",
            ),
            (
                "Classical Variation, with Nd2 and Ng5",
                "e4 c6 d4 d5 Nd2 dxe4 Nxe4 Bf5 Ng5 e6 N1f3 h6 Nxf7 Kxf7 Ne5+ Ke8 Qh5+ g6 Nxg6 Nf6 Qe2 Bxg6",
            ),
            (
                "Nf3, with exd5 and Nc3",
                "e4 c6 Nf3 d5 exd5 cxd5 Nc3 Nc6 d4 Bg4 h3 Bxf3 Qxf3 e6",
            ),
            (
                "Nf3, with exd5 and Bb5+",
                "e4 c6 Nf3 d5 exd5 cxd5 Bb5+ Bd7 Bxd7+ Nxd7 O-O Ngf6 d4 e6 Bg5 Be7",
            ),
            (
                "Nf3, with d3",
                "e4 c6 Nf3 d5 d3 dxe4 Ng5 exd3 Bxd3 Nd7 O-O e6 Ne4 Ngf6 Nbc3 Be7 Re1 O-O",
            ),
        ],
    );
}

#[test]
fn the_queens_pawn_game_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsD4,
        "queens-pawn-game",
        "Queen's Pawn Game (1...d5)",
        "D00",
        &[
            (
                "Queen's Gambit Declined",
                "d4 d5 c4 e6 Nc3 Nf6 Bg5 Be7 e3 O-O Nf3 Nbd7",
            ),
            (
                "London System",
                "d4 d5 Bf4 Nf6 e3 c5 c3 Nc6 Nd2 e6 Ngf3 Bd6",
            ),
            ("Colle System", "d4 d5 Nf3 Nf6 e3 e6 Bd3 c5 c3 Nc6 O-O Bd6"),
            (
                "London System, with an Early Nf3",
                "d4 d5 Bf4 Nf6 Nf3 e6 e3 c5 c3 Nc6 Nbd2 Bd6 Bg3 O-O Bd3 b6",
            ),
            (
                "London System, with Bxd6",
                "d4 d5 Bf4 Nf6 e3 c5 Nf3 e6 c3 Nc6 Bd3 Bd6 Bxd6 Qxd6 O-O O-O",
            ),
            (
                "London System, with dxc5",
                "d4 d5 Bf4 Nf6 e3 c5 dxc5 e6 Nf3 Bxc5 Bd3 Nc6 O-O O-O",
            ),
            (
                "London System, with Nc3",
                "d4 d5 Bf4 Nf6 Nc3 e6 e3 Bb4 Nf3 Ne4 Bd3 Nxc3 bxc3 Bxc3+",
            ),
            (
                "London System, with Nf3 First",
                "d4 d5 Nf3 Nf6 Bf4 e6 e3 c5 c3 Nc6 Bd3 Bd6 Bg3 O-O Nbd2 b6",
            ),
            (
                "Torre Attack",
                "d4 d5 Nf3 Nf6 Bg5 e6 e3 Be7 Bd3 c5 c3 Nc6 Nbd2 O-O",
            ),
            (
                "Nf3, with Nc3 and Bg5",
                "d4 d5 Nf3 Nf6 Nc3 e6 Bg5 Be7 e3 O-O Bd3 c5",
            ),
            (
                "Catalan, with Nf3 and g3",
                "d4 d5 Nf3 Nf6 g3 e6 Bg2 Be7 O-O O-O c4 dxc4 Qc2 a6 Qxc4 b5",
            ),
            (
                "Queen's Gambit, with Nf3 First",
                "d4 d5 Nf3 Nf6 c4 e6 Nc3 Be7 Bf4 O-O e3 c5 dxc5 Bxc5",
            ),
            (
                "Colle System, with b3",
                "d4 d5 Nf3 Nf6 e3 e6 Bd3 c5 b3 Nc6 O-O Be7 Bb2 O-O",
            ),
            (
                "Rapport-Jobava System, with Nf3",
                "d4 d5 Nc3 Nf6 Bf4 e6 e3 Bb4 Bd3 c5 Nf3 c4 Be2 Ne4 O-O Nxc3 bxc3 Bxc3",
            ),
            (
                "Rapport-Jobava System, with a3",
                "d4 d5 Nc3 Nf6 Bf4 e6 e3 Bb4 a3 Bxc3+ bxc3 c5 Nf3 Qa5 Qd2 Ne4",
            ),
            (
                "Rapport-Jobava System, with Nb5",
                "d4 d5 Nc3 Nf6 Bf4 e6 Nb5 Na6 e3 c6 Nc3 Nc7 Nf3 Be7 Bd3 O-O",
            ),
            (
                "Veresov Attack",
                "d4 d5 Nc3 Nf6 Bg5 e6 e3 Be7 Nf3 O-O Bd3 c5 dxc5 Bxc5",
            ),
            (
                "Nc3, with Nf3 and e3",
                "d4 d5 Nc3 Nf6 Nf3 e6 e3 c5 Bd3 c4 Be2 Bb4 O-O O-O",
            ),
            (
                "Blackmar-Diemer Gambit, with Bd3",
                "d4 d5 Nc3 Nf6 e4 dxe4 f3 exf3 Nxf3 Bf5 Bd3 Bxd3 Qxd3 e6 O-O c6",
            ),
            (
                "Blackmar-Diemer Gambit",
                "d4 d5 e4 dxe4 Nc3 Nf6 f3 exf3 Nxf3 Bf5 Bc4 e6 O-O c6",
            ),
            (
                "Blackmar Gambit, with f3",
                "d4 d5 e4 dxe4 f3 Nf6 fxe4 Nxe4 Nf3 Bf5 Bd3 e6 O-O Be7",
            ),
            (
                "e3, with Nf3 and Be2",
                "d4 d5 e3 Nf6 Nf3 e6 Be2 c5 O-O Nc6 c3 Bd6",
            ),
            (
                "Stonewall Attack",
                "d4 d5 e3 Nf6 Bd3 c5 c3 Nc6 f4 Bg4 Nf3 e6 O-O Bd6",
            ),
            (
                "e3, with c4",
                "d4 d5 e3 Nf6 c4 e6 Nc3 Be7 Nf3 O-O Bd3 dxc4 Bxc4 c5",
            ),
            (
                "Queen's Gambit Declined, with Nf3 and Bg5",
                "d4 d5 c4 e6 Nc3 Nf6 Nf3 Be7 Bg5 O-O e3 Nbd7 Bd3 dxc4 Bxc4 c5",
            ),
            (
                "Queen's Gambit Declined, with Nf3 and Bf4",
                "d4 d5 c4 e6 Nc3 Nf6 Nf3 Be7 Bf4 O-O e3 c5 dxc5 Bxc5",
            ),
            (
                "Queen's Gambit Declined, with an Early Bf4",
                "d4 d5 c4 e6 Nc3 Nf6 Bf4 Be7 e3 O-O Nf3 c5 dxc5 Bxc5",
            ),
            (
                "Queen's Gambit Declined, with e3",
                "d4 d5 c4 e6 Nc3 Nf6 e3 Be7 Nf3 O-O Bd3 dxc4 Bxc4 c5",
            ),
            (
                "Queen's Gambit Declined, Exchange with Nf3",
                "d4 d5 c4 e6 Nc3 Nf6 cxd5 exd5 Nf3 c6 Bg5 Be7 e3 Bf5",
            ),
            (
                "Queen's Gambit Declined, Exchange",
                "d4 d5 c4 e6 cxd5 exd5 Nc3 Nf6 Bg5 Be7 e3 O-O Bd3 c6 Nf3 Nbd7",
            ),
            (
                "Catalan Opening",
                "d4 d5 c4 e6 Nf3 Nf6 g3 Be7 Bg2 O-O O-O dxc4 Qc2 a6 Qxc4 b5",
            ),
            (
                "Queen's Gambit Declined, with Nf3 and e3",
                "d4 d5 c4 e6 Nf3 Nf6 Nc3 Be7 e3 O-O Bd3 dxc4 Bxc4 c5",
            ),
            (
                "Queen's Gambit Declined, with Bg5 and Rc1",
                "d4 d5 c4 e6 Nf3 Nf6 Bg5 Be7 e3 O-O Nc3 Nbd7 Rc1 c6",
            ),
            (
                "Queen's Gambit Declined, with an Early e3",
                "d4 d5 c4 e6 e3 Nf6 Nf3 Be7 Bd3 O-O O-O dxc4 Bxc4 c5",
            ),
            (
                "Queen's Gambit Declined, with a3",
                "d4 d5 c4 e6 a3 Nf6 Nc3 Be7 Nf3 O-O e3 Nbd7 Bd3 dxc4 Bxc4 c5",
            ),
            ("c3, with Bf4", "d4 d5 c3 Nf6 Bf4 c5 e3 Nc6 Nd2 e6 Ngf3 Bd6"),
            (
                "Levitsky Attack",
                "d4 d5 Bg5 Nf6 e3 e6 Nf3 Be7 Bd3 c5 c3 Nc6",
            ),
        ],
    );
}

#[test]
fn the_slav_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsD4,
        "slav-defense",
        "Slav Defense",
        "D10",
        &[
            (
                "Main Line",
                "d4 d5 c4 c6 Nc3 Nf6 Nf3 dxc4 a4 Bf5 e3 e6 Bxc4 Bb4 O-O O-O",
            ),
            (
                "Slav Defense, with Bg5",
                "d4 d5 c4 c6 Nc3 Nf6 Bg5 dxc4 e4 b5 e5 Nd5",
            ),
            ("Geller Gambit", "d4 d5 c4 c6 Nf3 Nf6 Nc3 dxc4 e4 b5 e5 Nd5"),
            (
                "Slav Defense, with e3",
                "d4 d5 c4 c6 e3 Nf6 Nf3 Bf5 Nc3 e6 Bd3 Bg6",
            ),
            (
                "Exchange Variation",
                "d4 d5 c4 c6 cxd5 cxd5 Nc3 Nf6 Nf3 Nc6 Bf4 Bf5 e3 e6 Bd3 Bxd3 Qxd3 Bd6 Bxd6 Qxd6 O-O O-O",
            ),
            ("Slav Defense, with c5", "d4 d5 c4 c6 c5 e5 e3 Nd7 Nf3 e4"),
            (
                "Nc3 and e3, with Bd3",
                "d4 d5 c4 c6 Nc3 Nf6 e3 Bf5 Bd3 Bxd3 Qxd3 e6 Nf3 Bb4 O-O O-O",
            ),
            (
                "Nc3 and e3, with cxd5",
                "d4 d5 c4 c6 Nc3 Nf6 e3 Bf5 Nf3 e6 cxd5 cxd5 Bd3 Bxd3 Qxd3 Nc6 O-O Bd6",
            ),
            (
                "Nc3 and e3, with Nh4",
                "d4 d5 c4 c6 Nc3 Nf6 e3 Bf5 Nf3 e6 Nh4 Bg6 Nxg6 hxg6 Bd3 Nbd7 O-O Bd6",
            ),
            (
                "Nc3 and Bf4, with e3",
                "d4 d5 c4 c6 Nc3 Nf6 Bf4 dxc4 e3 b5 a4 Qb6 Nf3 e6 Be2 Bb4 O-O O-O",
            ),
            (
                "Nc3 and Bf4, with e4",
                "d4 d5 c4 c6 Nc3 Nf6 Bf4 dxc4 e4 b5 e5 Nd5 Nxd5 cxd5",
            ),
            (
                "Nc3 and Bf4, with Nf3",
                "d4 d5 c4 c6 Nc3 Nf6 Bf4 dxc4 Nf3 b5 e4 e6 Be2 Bb7 O-O Be7",
            ),
            (
                "Exchange Variation, with Bg5",
                "d4 d5 c4 c6 Nc3 Nf6 cxd5 cxd5 Bg5 Nc6 e3 e6 Nf3 Be7 Bd3 O-O O-O h6",
            ),
            (
                "Slav Defense, with Bg5 and e3",
                "d4 d5 c4 c6 Nc3 Nf6 Bg5 dxc4 e3 b5 Nf3 e6 Be2 Bb7 O-O Be7",
            ),
            (
                "Slav Defense, with Bg5 and Bxf6",
                "d4 d5 c4 c6 Nc3 Nf6 Bg5 dxc4 Bxf6 exf6 e3 Be6 Nf3 Nd7 Be2 Bd6 O-O O-O",
            ),
            (
                "Main Line, with e3",
                "d4 d5 c4 c6 Nc3 Nf6 Nf3 dxc4 e3 b5 a4 b4 Na2 e6 Bxc4 Be7 O-O O-O",
            ),
            (
                "Main Line, with Bg5",
                "d4 d5 c4 c6 Nc3 Nf6 Nf3 dxc4 Bg5 b5 e4 b4 Na4 Nxe4",
            ),
            (
                "Nf3 and e3, with Bd3",
                "d4 d5 c4 c6 Nf3 Nf6 e3 Bf5 Bd3 Bxd3 Qxd3 e6 O-O Nbd7 Nc3 Bb4",
            ),
            (
                "Nf3, with g3",
                "d4 d5 c4 c6 Nf3 Nf6 g3 Bf5 Bg2 e6 O-O Be7 Nc3 O-O",
            ),
            (
                "Nf3, with Bf4",
                "d4 d5 c4 c6 Nf3 Nf6 Bf4 dxc4 e3 b5 a4 e6 Be2 Bb4+ Nc3 O-O",
            ),
            (
                "Slav Defense, with e3 and Qb3",
                "d4 d5 c4 c6 e3 Nf6 Nc3 Bf5 cxd5 cxd5 Qb3 Nc6 Qxb7 Bd7 Qb3 e5 dxe5 Nxe5",
            ),
            (
                "Exchange Variation, with Bxf6",
                "d4 d5 c4 c6 cxd5 cxd5 Nc3 Nf6 Bg5 Nc6 Bxf6 exf6 e3 Be6",
            ),
            (
                "Exchange Variation, with e3",
                "d4 d5 c4 c6 cxd5 cxd5 Nc3 Nf6 Nf3 Nc6 e3 e6 Bd3 Bd6 O-O O-O",
            ),
            (
                "Exchange Variation, with Bf4",
                "d4 d5 c4 c6 cxd5 cxd5 Nc3 Nf6 Bf4 Nc6 e3 Bf5 Bd3 Bxd3 Qxd3 e6 Nf3 Bd6",
            ),
            (
                "Slav Defense, with c5 and dxe5",
                "d4 d5 c4 c6 c5 e5 dxe5 Bxc5 Nf3 Ne7 e3 O-O Bd3 Ng6",
            ),
            (
                "Slav Defense, with an Early Bf4",
                "d4 d5 c4 c6 Bf4 dxc4 e3 b5 a4 Bb7 Nf3 e6 Be2 Bb4+ Nc3 Nf6",
            ),
            (
                "Slav Defense, with e4",
                "d4 d5 c4 c6 e4 dxe4 Nc3 Nf6 f3 exf3 Nxf3 Bg4",
            ),
        ],
    );
}

#[test]
fn the_sicilian_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsE4,
        "sicilian-defense",
        "Sicilian Defense",
        "B20",
        &[
            (
                "Accelerated Dragon",
                "e4 c5 Nf3 Nc6 d4 cxd4 Nxd4 g6 Nc3 Bg7 Be3 Nf6 Bc4 O-O",
            ),
            (
                "Accelerated Dragon, with a Knight Trade",
                "e4 c5 Nf3 Nc6 d4 cxd4 Nxd4 g6 Nxc6 bxc6 Nc3 Bg7 Bc4 d6 O-O Nf6",
            ),
            (
                "Sicilian Defense, with Nf3 and Bc4",
                "e4 c5 Nf3 Nc6 Bc4 g6 O-O Bg7 c3 e6 d4 cxd4 cxd4 d5",
            ),
            (
                "Sicilian Defense, with an Early Ng5",
                "e4 c5 Nf3 Nc6 Bc4 g6 Ng5 e6 d3 Bg7 O-O Nge7",
            ),
            (
                "Sicilian Defense, with Nf3 and Nc3",
                "e4 c5 Nf3 Nc6 Nc3 g6 Bc4 Bg7 O-O e6 d3 Nge7",
            ),
            (
                "Rossolimo Variation",
                "e4 c5 Nf3 Nc6 Bb5 g6 Bxc6 dxc6 d3 Bg7 O-O Nf6",
            ),
            (
                "Sicilian Defense, with Nf3 and c3",
                "e4 c5 Nf3 Nc6 c3 Nf6 e5 Nd5 d4 cxd4 cxd4 d6",
            ),
            (
                "Alapin Variation",
                "e4 c5 c3 Nf6 e5 Nd5 d4 cxd4 Nf3 Nc6 cxd4 d6",
            ),
            (
                "Smith-Morra Gambit",
                "e4 c5 d4 cxd4 c3 Nf6 e5 Nd5 Nf3 Nc6 cxd4 d6",
            ),
            (
                "Sicilian Defense, with an Early Queen",
                "e4 c5 d4 cxd4 Qxd4 Nc6 Qd1 g6 Nf3 Bg7 Nc3 Nf6",
            ),
            (
                "Bowdler Attack",
                "e4 c5 Bc4 Nc6 Nf3 g6 O-O Bg7 d3 e6 Nc3 Nge7",
            ),
            (
                "Bowdler Attack, with Qf3",
                "e4 c5 Bc4 Nc6 Qf3 e6 Nc3 Nf6 d3 Nd4 Qd1 d5",
            ),
            (
                "Closed Sicilian",
                "e4 c5 Nc3 Nc6 Nf3 g6 d4 cxd4 Nxd4 Bg7 Be3 Nf6 Bc4 O-O",
            ),
            (
                "Grand Prix Attack",
                "e4 c5 Nc3 Nc6 f4 g6 Nf3 Bg7 Bc4 e6 O-O Nge7",
            ),
            (
                "Sicilian Defense, with d3",
                "e4 c5 d3 Nc6 Nf3 g6 Be2 Bg7 O-O e6 Nc3 Nge7",
            ),
            (
                "d3, with Nc3 and Be3",
                "e4 c5 d3 Nc6 Nc3 g6 Be3 d6 Nf3 Bg7 Qd2 Nf6",
            ),
            ("d3, with c4", "e4 c5 d3 Nc6 c4 e5 Nc3 g6 Nf3 Bg7 Be2 Nge7"),
            (
                "Nf3 and d3, with g3",
                "e4 c5 Nf3 Nc6 d3 g6 g3 Bg7 Bg2 e6 O-O Nge7",
            ),
            (
                "Sicilian Defense, with Qh5",
                "e4 c5 Qh5 Nf6 Qxc5 Nxe4 Qe3 d5 d3 Nf6 Nf3 Nc6",
            ),
            ("Qh5, with Qf3", "e4 c5 Qh5 Nf6 Qf3 Nc6 Bc4 Nd4 Qd1 Nxe4"),
            (
                "Sicilian Defense, with c4",
                "e4 c5 c4 Nc6 Nf3 e5 Nc3 g6 d3 Bg7 Be2 Nge7 O-O O-O",
            ),
            (
                "c4, with Nc3 and f4",
                "e4 c5 c4 Nc6 Nc3 g6 d3 Bg7 f4 d6 Nf3 e6 Be2 Nge7",
            ),
            (
                "Sicilian Defense, with Qf3 and c3",
                "e4 c5 Qf3 Nc6 Bc4 e6 c3 Nf6 d3 d5 exd5 exd5 Bb3 Bg4 Qg3 Bd6",
            ),
            (
                "Qf3, with Bc4 and Nh3",
                "e4 c5 Qf3 Nc6 Bc4 e6 Nh3 Nf6 d3 Nd4 Qd1 d5 exd5 exd5",
            ),
            (
                "Qf3, with an Early c3",
                "e4 c5 Qf3 Nc6 c3 Nf6 d3 d5 exd5 Nxd5",
            ),
            (
                "Sicilian Defense, with e5",
                "e4 c5 e5 Nc6 Nf3 Qc7 Qe2 g6 Nc3 Bg7",
            ),
            ("e5, with f4", "e4 c5 e5 Nc6 f4 d6 Nf3 e6 exd6 Bxd6 g3 Nf6"),
            (
                "Nf3 and e5, with d4",
                "e4 c5 Nf3 Nc6 e5 Qc7 d4 cxd4 Nxd4 Qxe5+ Be3 Nf6 Nc3 d5",
            ),
            (
                "Bowdler Attack, with Qh5",
                "e4 c5 Bc4 Nc6 Qh5 e6 Nf3 Nf6 Qh4 d5 exd5 exd5 Bb5 Be7",
            ),
            (
                "Bowdler Attack, with Qh5 and Qh3",
                "e4 c5 Bc4 Nc6 Qh5 e6 Nf3 Nf6 Qh3 d5 exd5 exd5 Qh4 dxc4",
            ),
            (
                "Bowdler Attack, with Qh5 and c3",
                "e4 c5 Bc4 Nc6 Qh5 e6 c3 Nf6 Qf3 Ne5 Qe2 Nxc4 Qxc4 d5",
            ),
            (
                "Bowdler Attack, with d3 and Be3",
                "e4 c5 Bc4 Nc6 d3 g6 Nc3 Bg7 Be3 d6 Nf3 Nf6",
            ),
            (
                "Bowdler Attack, with Nc3 and f4",
                "e4 c5 Bc4 Nc6 Nc3 g6 d3 Bg7 f4 e6 Nf3 Nge7 O-O O-O",
            ),
            (
                "Bowdler Attack, with c3 and d4",
                "e4 c5 Bc4 Nc6 c3 e6 d4 d5 exd5 exd5 Bb5 cxd4 cxd4 Bb4+",
            ),
            (
                "Bowdler Attack, with c3 and Nf3",
                "e4 c5 Bc4 Nc6 c3 e6 Nf3 d5 exd5 exd5 Bb5 Bd6 O-O Ne7",
            ),
            (
                "Sicilian Defense, with f4",
                "e4 c5 f4 Nc6 Nf3 g6 Bc4 Bg7 O-O e6 c3 d5",
            ),
            (
                "f4, with c3",
                "e4 c5 f4 Nc6 Nf3 g6 c3 d5 e5 Nh6 d4 cxd4 cxd4 Bg4",
            ),
            (
                "Early Ng5, with Qf3",
                "e4 c5 Nf3 Nc6 Bc4 g6 Ng5 e6 Qf3 Qxg5 d4 Qxc1+ Qd1 Qxd1+ Kxd1 Nxd4",
            ),
            (
                "Early Ng5, with Castling",
                "e4 c5 Nf3 Nc6 Bc4 g6 Ng5 e6 O-O Qxg5 d3 Qe7",
            ),
            (
                "Early Ng5, with f4",
                "e4 c5 Nf3 Nc6 Bc4 g6 Ng5 e6 f4 d5 exd5 exd5 Bb5 Bg7",
            ),
            (
                "Nf3 and Nc3, with Ng5",
                "e4 c5 Nf3 Nc6 Nc3 g6 Bc4 Bg7 Ng5 e6 d3 Nge7 O-O O-O",
            ),
            (
                "Bowdler Attack, with Ng5",
                "e4 c5 Bc4 Nc6 Nf3 g6 Ng5 e6 d3 Bg7 Qf3 Nf6 Qd1 d5",
            ),
            (
                "Nf3 and Bc4, with d3",
                "e4 c5 Nf3 Nc6 Bc4 g6 d3 Bg7 c3 e6 O-O Nge7 Bb3 O-O",
            ),
            (
                "Nf3 and Bc4, with Nc3 and Bg5",
                "e4 c5 Nf3 Nc6 Bc4 g6 Nc3 Bg7 d3 e6 Bg5 Nge7 Qd2 h6",
            ),
            (
                "Nf3 and Bc4, with d4",
                "e4 c5 Nf3 Nc6 Bc4 g6 d4 cxd4 Nxd4 Bg7 Nxc6 bxc6 O-O d6 Nc3 Nf6",
            ),
            (
                "Nf3 and Bc4, with c3",
                "e4 c5 Nf3 Nc6 Bc4 g6 c3 e6 d4 cxd4 cxd4 d5 exd5 exd5 Bb3 Bg7",
            ),
            (
                "Nf3 and c3, with d4",
                "e4 c5 Nf3 Nc6 c3 Nf6 d4 cxd4 cxd4 Nxe4 d5 Qa5+ Nc3 Nxc3 bxc3 Ne5",
            ),
            (
                "Early Queen, with Qe3",
                "e4 c5 d4 cxd4 Qxd4 Nc6 Qe3 g6 Nc3 Bg7 Nf3 Nf6 e5 Ng4",
            ),
            (
                "Early Queen, with Qa4",
                "e4 c5 d4 cxd4 Qxd4 Nc6 Qa4 g6 Nf3 Bg7 Nc3 d6 Bb5 Bd7",
            ),
            (
                "Early Queen, with Qc4",
                "e4 c5 d4 cxd4 Qxd4 Nc6 Qc4 e6 Nf3 d5 exd5 exd5 Qa4 Bc5",
            ),
            (
                "Early Queen, with Qd3",
                "e4 c5 d4 cxd4 Qxd4 Nc6 Qd3 g6 Nc3 Bg7 Nf3 Nf6 Be2 O-O",
            ),
            (
                "Early Queen, with Qc3",
                "e4 c5 d4 cxd4 Qxd4 Nc6 Qc3 Nf6 e5 e6 exf6 Bb4 Qxb4 Nxb4",
            ),
            (
                "Smith-Morra Gambit, with cxd4",
                "e4 c5 d4 cxd4 c3 Nf6 cxd4 Nxe4 Bd3 d5 Nf3 Nc6",
            ),
            (
                "d4 and Nf3, with Bc4",
                "e4 c5 d4 cxd4 Nf3 Nc6 Bc4 Nf6 e5 Nxe5 Nxe5 Qa5+ c3 Qxe5+",
            ),
            (
                "Closed Sicilian, with a Knight Trade",
                "e4 c5 Nc3 Nc6 Nf3 g6 d4 cxd4 Nxd4 Bg7 Nxc6 bxc6 Bd3 Nf6 O-O O-O",
            ),
            (
                "Closed Sicilian, with Bb5",
                "e4 c5 Nc3 Nc6 Bb5 g6 Bxc6 dxc6 Nf3 Bg7 d3 Nf6",
            ),
            (
                "Nf3 and Nc3, with Bb5",
                "e4 c5 Nf3 Nc6 Nc3 g6 Bb5 Bg7 O-O d6 d3 Bd7",
            ),
            (
                "Closed Sicilian, with Bc4",
                "e4 c5 Nc3 Nc6 Bc4 g6 d3 Bg7 Nge2 e6 O-O Nge7",
            ),
            (
                "Nf3 and Nc3, with d3",
                "e4 c5 Nf3 Nc6 Nc3 g6 d3 Bg7 Be2 e6 O-O Nge7",
            ),
            (
                "Rossolimo Variation, with Castling",
                "e4 c5 Nf3 Nc6 Bb5 g6 O-O Bg7 c3 e5 d3 Nge7 Be3 d6",
            ),
            (
                "Accelerated Dragon, with Qd2 and f3",
                "e4 c5 Nf3 Nc6 d4 cxd4 Nxd4 g6 Nc3 Bg7 Be3 Nf6 Qd2 O-O f3 d5 exd5 Nxd5 Nxd5 Qxd5",
            ),
            (
                "Alapin Variation, with Bc4",
                "e4 c5 c3 Nf6 e5 Nd5 d4 cxd4 cxd4 d6 Nf3 Nc6 Bc4 Nb6 Bb3 dxe5 Nxe5 Nxe5 dxe5 Qxd1+ Bxd1 Bd7",
            ),
            (
                "Alapin Variation, with f3",
                "e4 c5 c3 Nf6 f3 e5 d4 cxd4 cxd4 exd4 Qxd4 Nc6",
            ),
            (
                "Sicilian Defense, with Nf3 and c4",
                "e4 c5 Nf3 Nc6 c4 e5 d3 g6 Nc3 Bg7 g3 Nge7",
            ),
            (
                "Sicilian Defense, with Bb5",
                "e4 c5 Bb5 a6 Bc4 e6 Nf3 d5 exd5 exd5 Bb3 c4 Ba4+ b5",
            ),
            ("Bb5, with Ba4", "e4 c5 Bb5 a6 Ba4 b5 Bb3 c4"),
            (
                "Sicilian Defense, with f3",
                "e4 c5 f3 Nc6 Bc4 e6 Ne2 d5 exd5 exd5 Bb5 Bd6",
            ),
        ],
    );
}

#[test]
fn the_french_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsE4,
        "french-defense",
        "French Defense",
        "C00",
        &[
            (
                "Advance Variation",
                "e4 e6 d4 d5 e5 c5 c3 Nc6 Nf3 Qb6 Be2 cxd4 cxd4 Nge7",
            ),
            (
                "Advance Variation, with Bb5",
                "e4 e6 d4 d5 e5 c5 Nf3 Nc6 Bb5 Bd7 O-O Nxe5 Bxd7+ Nxd7",
            ),
            (
                "Advance Variation, with dxc5",
                "e4 e6 d4 d5 e5 c5 dxc5 Bxc5 Nf3 Nc6 Bd3 Nge7",
            ),
            (
                "Exchange Variation",
                "e4 e6 d4 d5 exd5 exd5 Nf3 Nf6 Bd3 Bd6 O-O O-O",
            ),
            (
                "Exchange Variation, with Nc3",
                "e4 e6 d4 d5 exd5 exd5 Nc3 Nf6 Nf3 Bd6 Bd3 O-O",
            ),
            (
                "Steinitz Variation",
                "e4 e6 d4 d5 Nc3 Nf6 e5 Nfd7 f4 c5 Nf3 Nc6",
            ),
            (
                "Classical Variation",
                "e4 e6 d4 d5 Nc3 Nf6 Bg5 Be7 e5 Nfd7 Bxe7 Qxe7 f4 O-O Nf3 c5",
            ),
            (
                "Tarrasch Variation",
                "e4 e6 d4 d5 Nd2 Nf6 e5 Nfd7 Bd3 c5 c3 Nc6",
            ),
            (
                "French Defense, with Nf3 and exd5",
                "e4 e6 Nf3 d5 exd5 exd5 d4 Nf6 Bd3 Bd6 O-O O-O",
            ),
            (
                "French Defense, with Nf3 and e5",
                "e4 e6 Nf3 d5 e5 c5 d4 Nc6 c3 Qb6 Be2 cxd4 cxd4 Nge7",
            ),
            (
                "French Defense, with Nc3",
                "e4 e6 Nc3 d5 exd5 exd5 d4 Nf6 Nf3 Bd6 Bd3 O-O",
            ),
            (
                "French Defense, with Bc4",
                "e4 e6 Bc4 d5 exd5 exd5 Bb3 Nf6 d4 Bd6 Nf3 O-O",
            ),
            (
                "French Defense, with an Early e5",
                "e4 e6 e5 d5 d4 c5 c3 Nc6 Nf3 Qb6 Be2 cxd4 cxd4 Nge7",
            ),
            (
                "King's Indian Attack",
                "e4 e6 d3 d5 Nd2 Nf6 Ngf3 c5 g3 Nc6 Bg2 Be7",
            ),
            (
                "Nf3 and Nc3, with e5",
                "e4 e6 Nf3 d5 Nc3 Nf6 e5 Nfd7 d4 c5 Be3 Nc6 Bb5 cxd4 Nxd4 Ndxe5",
            ),
            (
                "Nf3 and Nc3, with exd5",
                "e4 e6 Nf3 d5 Nc3 Nf6 exd5 exd5 d4 Bd6 Bg5 c6 Bd3 O-O O-O Bg4",
            ),
            (
                "Nf3 and Nc3, with d3",
                "e4 e6 Nf3 d5 Nc3 Nf6 d3 d4 Ne2 c5 g3 Nc6 Bg2 Be7 O-O e5",
            ),
            (
                "Nf3 and Nc3, with d4",
                "e4 e6 Nf3 d5 Nc3 Nf6 d4 dxe4 Ne5 Nbd7 Bg5 Be7 Nxd7 Bxd7",
            ),
            (
                "Nf3 and d3, with exd5",
                "e4 e6 Nf3 d5 d3 Nf6 exd5 exd5 Be2 Bd6 O-O O-O Bg5 h6",
            ),
            (
                "Nf3 and d3, with e5",
                "e4 e6 Nf3 d5 d3 Nf6 e5 Nfd7 d4 c5 c3 Nc6 Bb5 Qb6 Bxc6 bxc6",
            ),
            (
                "Nf3 and d3, with Bg5",
                "e4 e6 Nf3 d5 d3 Nf6 Bg5 dxe4 dxe4 Qxd1+ Kxd1 Nxe4",
            ),
            (
                "Nf3 and exd5, with Nc3 and Bb5",
                "e4 e6 Nf3 d5 exd5 exd5 Nc3 Nf6 Bb5+ c6 Ba4 Bd6 O-O O-O d4 Bg4",
            ),
            (
                "Nf3 and exd5, with Bb5",
                "e4 e6 Nf3 d5 exd5 exd5 Bb5+ c6 Ba4 Bd6 O-O Ne7 d4 O-O",
            ),
            (
                "Nf3 and exd5, with Qe2",
                "e4 e6 Nf3 d5 exd5 exd5 Qe2+ Be7 d4 Nf6 Bg5 O-O Nc3 Re8",
            ),
            (
                "Nf3 and exd5, with Bg5",
                "e4 e6 Nf3 d5 exd5 exd5 d4 Nf6 Bg5 Be7 Nc3 O-O Bd3 h6 Bh4 Nc6",
            ),
            (
                "Nf3, with d4 and Ne5",
                "e4 e6 Nf3 d5 d4 dxe4 Ne5 Nf6 Bg5 Be7 Nc3 Nbd7",
            ),
            (
                "Nf3, with d4 and Ng5",
                "e4 e6 Nf3 d5 d4 dxe4 Ng5 Nf6 Nc3 Bb4 Bd2 Qxd4",
            ),
            (
                "Nf3 and e5, with dxc5",
                "e4 e6 Nf3 d5 e5 c5 d4 Nc6 dxc5 Bxc5 Bb5 Ne7 O-O O-O",
            ),
            (
                "Nf3 and e5, with Bb5",
                "e4 e6 Nf3 d5 e5 c5 Bb5+ Bd7 Bxd7+ Qxd7 O-O Nc6 c3 Nge7 d4 cxd4 cxd4 Nf5",
            ),
            (
                "Nf3 and e5, with Bd3",
                "e4 e6 Nf3 d5 e5 c5 c3 Nc6 d4 Qb6 Bd3 cxd4 cxd4 Bd7 O-O Nxd4 Nxd4 Qxd4",
            ),
            (
                "Nf3 and e5, with c3 and Bb5",
                "e4 e6 Nf3 d5 e5 c5 c3 Nc6 Bb5 Bd7 O-O Nxe5 Bxd7+ Nxd7",
            ),
            (
                "Nf3 and e5, with Nc3",
                "e4 e6 Nf3 d5 e5 c5 Nc3 Nc6 Bb5 Ne7 Bxc6+ Nxc6 d4 cxd4 Nxd4 Nxe5",
            ),
            (
                "Nf3, with Ne5 and Bb5",
                "e4 e6 Nf3 d5 Ne5 dxe4 Bb5+ c6 Bc4 Qd4 Bb3 Qxe5",
            ),
            (
                "Nf3, with Ne5 and Qh5",
                "e4 e6 Nf3 d5 Ne5 dxe4 Qh5 g6 Nxg6 fxg6 Qe5 Nf6",
            ),
            (
                "Nf3, with Bb5",
                "e4 e6 Nf3 d5 Bb5+ c6 Ba4 dxe4 Ne5 Qd4 Bb3 Qxe5",
            ),
            (
                "Nf3, with Bd3",
                "e4 e6 Nf3 d5 Bd3 dxe4 Bxe4 Nf6 Bd3 c5 O-O Nc6",
            ),
            (
                "French Defense, with Qf3",
                "e4 e6 Qf3 d5 exd5 exd5 Nc3 Nf6 d4 Nc6 Bb5 Bd7",
            ),
            (
                "Qf3, with c4",
                "e4 e6 Qf3 d5 exd5 exd5 c4 d4 c5 Bxc5 Bc4 Qe7+ Ne2 Nf6",
            ),
            (
                "Qf3, with e5",
                "e4 e6 Qf3 d5 e5 c5 c3 Nc6 d4 cxd4 cxd4 Nxd4",
            ),
            (
                "French Defense, with Qh5",
                "e4 e6 Qh5 d5 exd5 Nf6 Qe5 Bd6 Qe2 O-O",
            ),
            (
                "Bc4, with Bb5",
                "e4 e6 Bc4 d5 exd5 exd5 Bb5+ c6 Ba4 Bd6 d4 Nf6 Nf3 O-O",
            ),
            (
                "Bc4, with Bd3",
                "e4 e6 Bc4 d5 exd5 exd5 Bd3 Nf6 Nf3 Bd6 O-O O-O",
            ),
            (
                "Bc4, with Bb3 and Nf3",
                "e4 e6 Bc4 d5 exd5 exd5 Bb3 Nf6 Nf3 Bd6 O-O O-O d4 Bg4",
            ),
            (
                "French Defense, with f4",
                "e4 e6 f4 d5 e5 c5 Nf3 Nc6 Bb5 Bd7 O-O Nxe5 Bxd7+ Nxd7",
            ),
            ("f4, with exd5", "e4 e6 f4 d5 exd5 exd5 Nf3 Bd6 d4 Nf6"),
            (
                "Early e5, with exd6",
                "e4 e6 e5 d5 exd6 Bxd6 d4 Nf6 Nf3 O-O Bd3 c5",
            ),
            (
                "Nc3, with e5",
                "e4 e6 Nc3 d5 e5 c5 d4 cxd4 Qxd4 Nc6 Bb5 Bd7 Bxc6 bxc6",
            ),
            (
                "Advance Variation, with c3 and Bb5",
                "e4 e6 d4 d5 e5 c5 c3 Nc6 Bb5 Bd7 Nf3 Nxe5 Nxe5 Bxb5",
            ),
            (
                "Advance Variation, with Bxc6",
                "e4 e6 d4 d5 e5 c5 c3 Nc6 Bb5 Bd7 Bxc6 Bxc6 Nf3 Ne7 O-O Nf5",
            ),
            (
                "Advance Variation, with Nc3",
                "e4 e6 d4 d5 e5 c5 Nf3 Nc6 Nc3 cxd4 Nxd4 Nxe5",
            ),
            (
                "Advance Variation, with Bb5 and Bxc6",
                "e4 e6 d4 d5 e5 c5 Nf3 Nc6 Bb5 Bd7 Bxc6 Bxc6 O-O Ne7 c3 Nf5",
            ),
            (
                "Advance Variation, with an Early Bb5",
                "e4 e6 d4 d5 e5 c5 Bb5+ Bd7 Bxd7+ Qxd7 Nf3 Nc6 dxc5 Bxc5 O-O Nge7",
            ),
            (
                "Advance Variation, with Be3",
                "e4 e6 d4 d5 e5 c5 Be3 cxd4 Bxd4 Nc6 Nf3 Nge7",
            ),
            (
                "Steinitz Variation, with Nf3 and Bb5",
                "e4 e6 d4 d5 Nc3 Nf6 e5 Nfd7 Nf3 c5 Bb5 Nc6 O-O a6 Bxc6 bxc6",
            ),
            (
                "Exchange Variation, with Qe2",
                "e4 e6 d4 d5 exd5 exd5 Qe2+ Be7 Bg5 Nc6 Bxe7 Ngxe7",
            ),
            (
                "d4, with f3",
                "e4 e6 d4 d5 f3 dxe4 fxe4 Qh4+ g3 Qxe4+ Qe2 Qxh1",
            ),
            (
                "French Defense, with f3",
                "e4 e6 f3 d5 exd5 exd5 d4 Nf6 Bd3 Bd6",
            ),
            (
                "d3, with exd5",
                "e4 e6 d3 d5 exd5 exd5 Nf3 Nf6 Be2 Bd6 O-O O-O",
            ),
            (
                "French Defense, with c4",
                "e4 e6 c4 d5 cxd5 exd5 exd5 Nf6 Nc3 Nxd5 Bc4 Nb6 Bb3 Nc6",
            ),
        ],
    );
}

#[test]
fn the_scotch_game_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "scotch-game",
        "Scotch Game",
        "C44",
        &[
            (
                "Knight Trade, with d6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 d6 Nc3 Nf6 Bf4 Be7 O-O-O",
            ),
            (
                "Knight Trade, with Nf6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 Nf6 e5 Nh5 g4 c5 Qe4 g6 gxh5",
            ),
            (
                "Classical Variation",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Be3 Qf6 c3 Nge7 Bc4",
            ),
            (
                "Classical Variation, with Nf6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Be3 Nf6 Nxc6 bxc6 Bxc5",
            ),
            (
                "Scotch Four Knights",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nf6 Nc3 Bb4 Nxc6 bxc6 Bd3 O-O O-O",
            ),
            (
                "Scotch Game, with d6",
                "e4 e5 Nf3 Nc6 d4 d6 dxe5 dxe5 Qxd8+ Nxd8 Nxe5",
            ),
            (
                "Scotch Game, with Nf6",
                "e4 e5 Nf3 Nc6 d4 Nf6 dxe5 Nxe4 Bc4 Bc5 Qd5 O-O Qxe4",
            ),
            (
                "Knight Trade, with c5 and d6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 c5 Qe3 d6 Nc3 Nf6 Be2 Be7 Qg3 O-O Bf4",
            ),
            (
                "Knight Trade, with c5 and Nf6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 c5 Qe3 Nf6 e5 Nd5 Qf3 Nc7 Bc4",
            ),
            (
                "Knight Trade, with Qf6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 Qf6 e5 Qb6 Qxb6 axb6 Nc3 Bb4 Bd2",
            ),
            (
                "Knight Trade, with b6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 b6 Nc3 Bb7 Bf4 Nf6 O-O-O Be7 e5",
            ),
            (
                "Knight Trade, with b6 and Bc5",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 b6 Nc3 Bc5 Qxg7",
            ),
            (
                "Knight Trade, with Qe7",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 Qe7 Nc3 Nf6 Bf4 d6 O-O-O",
            ),
            (
                "Knight Trade, with Ne7",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 Ne7 Nc3 Nc6 Qe3 Bb4 Bd2 O-O O-O-O",
            ),
            (
                "Knight Trade, with Nf6 and Qe7",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 Nf6 e5 Qe7 Be3 Ng8 Nc3 c6 O-O-O",
            ),
            (
                "Knight Trade, with Nf6 and c5",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 Nf6 e5 c5 Qe3 Nd5 Qf3 Nb4 Bc4",
            ),
            (
                "Early Trade, with Nxd4",
                "e4 e5 Nf3 Nc6 d4 Nxd4 Nxd4 exd4 Qxd4 d6 Nc3 Nf6 Bf4 Be7 O-O-O O-O e5",
            ),
            (
                "Scotch Game, with Qf6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Qf6 Be3 Bc5 c3 Nge7 Bc4 O-O O-O",
            ),
            (
                "Scotch Game, with Qh4",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Qh4 Nc3 Bb4 Be2 Qxe4 Nb5 Bxc3+ bxc3 Kd8 O-O",
            ),
            (
                "Scotch Game, with Ne5 and Bxd4",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Ne5 Nc3 Bc5 f4 Bxd4 Qxd4 Nc6 Qxg7",
            ),
            (
                "Scotch Game, with Ne5 and Bb4",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Ne5 Nc3 Bb4 f4 Nc6 Nxc6 bxc6 Qd4",
            ),
            (
                "Scotch Game, with Bb4+",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bb4+ c3 Bc5 Be3 Qf6 Bc4 Nge7 O-O",
            ),
            (
                "Scotch Game, with exd4 and d6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 d6 Nc3 Nf6 Bb5 Bd7 Bxc6 bxc6 O-O Be7 Bf4",
            ),
            (
                "Scotch Game, with Nge7",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nge7 Nc3 g6 Bg5 Bg7 Nd5",
            ),
            (
                "Classical Variation, with Bxd4",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Be3 Bxd4 Bxd4 Nxd4 Qxd4 Qf6 e5 Qb6 Qxb6 axb6 Nc3",
            ),
            (
                "Classical Variation, with Nxd4",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Be3 Nxd4 Bxd4 Bxd4 Qxd4 Nf6 e5 Qe7 Be2 Ng8 Nc3",
            ),
            (
                "Classical Variation, with Bb6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Be3 Bb6 Nf5 Qf6 Bxb6 axb6 Nc3",
            ),
            (
                "Classical Variation, with d6",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Bc5 Be3 d6 Nxc6 bxc6 Bxc5 dxc5 Qxd8+ Kxd8 Nd2",
            ),
            (
                "Scotch Four Knights, with Bc5",
                "e4 e5 Nf3 Nc6 d4 exd4 Nxd4 Nf6 Nc3 Bc5 Be3 O-O Nxc6 bxc6 Bxc5",
            ),
            (
                "Scotch Game, with d6 and Nxe5",
                "e4 e5 Nf3 Nc6 d4 d6 dxe5 Nxe5 Nxe5 dxe5 Qxd8+ Kxd8 Bc4 f6 Be3",
            ),
            (
                "Scotch Game, with d6 and Bg4",
                "e4 e5 Nf3 Nc6 d4 d6 dxe5 Bg4 exd6 Bxd6 Nc3 Nf6 h3 Bxf3 Qxf3 O-O Be3",
            ),
            (
                "Scotch Game, with d6 and Kxd8",
                "e4 e5 Nf3 Nc6 d4 d6 dxe5 dxe5 Qxd8+ Kxd8 Nc3 Bg4 Bg5+ Nf6 Nd5",
            ),
            (
                "Scotch Game, with f6",
                "e4 e5 Nf3 Nc6 d4 f6 dxe5 fxe5 Bc4 Nf6 Ng5",
            ),
            (
                "Scotch Game, with f6 and Nxe5",
                "e4 e5 Nf3 Nc6 d4 f6 dxe5 Nxe5 Nxe5 fxe5 Qh5+ g6 Qxe5+",
            ),
            (
                "Scotch Game, with d5",
                "e4 e5 Nf3 Nc6 d4 d5 Nxe5 Nxe5 dxe5 dxe4 Qxd8+ Kxd8 Nc3",
            ),
            (
                "Scotch Game, with d5 and d4",
                "e4 e5 Nf3 Nc6 d4 d5 Nxe5 Nxe5 dxe5 d4 c3 dxc3 Qxd8+ Kxd8 Nxc3",
            ),
            (
                "Scotch Game, with d5 and dxe4",
                "e4 e5 Nf3 Nc6 d4 d5 Nxe5 dxe4 Bb5 Bd7 Nxd7 Qxd7 c3 O-O-O O-O",
            ),
            (
                "Scotch Game, with Bd6",
                "e4 e5 Nf3 Nc6 d4 Bd6 dxe5 Nxe5 Nxe5 Bxe5 f4",
            ),
            (
                "Scotch Game, with Nf6 and Ng4",
                "e4 e5 Nf3 Nc6 d4 Nf6 dxe5 Ng4 Bf4 Bc5 Bg3",
            ),
            (
                "Scotch Game, with an Early Bb4+",
                "e4 e5 Nf3 Nc6 d4 Bb4+ c3 Ba5 d5 Nce7 Nxe5",
            ),
            (
                "Scotch Game, with an Early Qf6",
                "e4 e5 Nf3 Nc6 d4 Qf6 d5 Nd4 Nxd4 exd4 Bd3",
            ),
        ],
    );
}

#[test]
fn the_replies_to_c4_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "c4-replies",
        "Replies to 1. c4",
        "A10",
        &[
            (
                "English Opening, with Nc3 and g3",
                "c4 e5 Nc3 Nf6 g3 d5 cxd5 Nxd5 Bg2 Nb6 Nf3 Nc6 O-O Be7 d3 O-O",
            ),
            (
                "Four Knights, with g3",
                "c4 e5 Nc3 Nf6 Nf3 Nc6 g3 d5 cxd5 Nxd5 Bg2 Nb6 O-O Be7 d3 O-O",
            ),
            (
                "Four Knights, with e3",
                "c4 e5 Nc3 Nf6 Nf3 Nc6 e3 d5 cxd5 Nxd5 Bb5 Nxc3 bxc3 Bd6 d3 O-O",
            ),
            (
                "Four Knights, with d4",
                "c4 e5 Nc3 Nf6 Nf3 Nc6 d4 exd4 Nxd4 Bb4 Nxc6 bxc6 g3 O-O Bg2 Re8",
            ),
            (
                "English Opening, with Nc3 and e3",
                "c4 e5 Nc3 Nf6 e3 d5 cxd5 Nxd5 Nf3 Nc6 Bb5 Nxc3 bxc3 Bd6 d3 O-O",
            ),
            (
                "English Opening, with Nc3 and e4",
                "c4 e5 Nc3 Nf6 e4 Bc5 Nf3 d6 d4 exd4 Nxd4 O-O Be2 Re8",
            ),
            (
                "English Opening, with Nc3 and d3",
                "c4 e5 Nc3 Nf6 d3 d5 cxd5 Nxd5 Nf3 Nc6 g3 Nb6 Bg2 Be7 O-O O-O",
            ),
            (
                "English Opening, with g3",
                "c4 e5 g3 Nf6 Bg2 d5 cxd5 Nxd5 Nc3 Nb6 Nf3 Nc6 O-O Be7 d3 O-O",
            ),
            (
                "English Opening, with e3 and d4",
                "c4 e5 e3 Nf6 d4 exd4 exd4 d5 Nc3 Bb4 Nf3 O-O Be2 dxc4 Bxc4 Re8+",
            ),
            (
                "English Opening, with e4",
                "c4 e5 e4 Bc5 Nf3 d6 d3 Nf6 Be2 O-O O-O Nc6",
            ),
            (
                "English Opening, with d4",
                "c4 e5 d4 exd4 Qxd4 Nc6 Qd1 Nf6 Nc3 Bb4 Bd2 O-O e3 Re8 Nf3 d6",
            ),
            (
                "English Opening, with Nf3",
                "c4 e5 Nf3 e4 Nd4 Nc6 Nxc6 dxc6 Nc3 Nf6 e3 Bf5",
            ),
        ],
    );
}

#[test]
fn the_replies_to_nf3_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "nf3-replies",
        "Replies to 1. Nf3",
        "A04",
        &[
            (
                "Queen's Gambit Declined",
                "Nf3 d5 d4 Nf6 c4 e6 Nc3 Be7 Bg5 O-O e3 Nbd7",
            ),
            (
                "London System",
                "Nf3 d5 d4 Nf6 Bf4 c5 e3 Nc6 c3 e6 Nbd2 Bd6",
            ),
            ("Colle System", "Nf3 d5 d4 Nf6 e3 e6 Bd3 c5 c3 Nc6 O-O Bd6"),
            (
                "Queen's Pawn Game, with Nc3",
                "Nf3 d5 d4 Nf6 Nc3 e6 Bg5 Be7 e3 O-O Bd3 c5",
            ),
            (
                "King's Indian Attack",
                "Nf3 d5 g3 Nf6 Bg2 e6 O-O Be7 d3 O-O Nbd2 c5",
            ),
            (
                "Tennison Gambit",
                "Nf3 d5 e4 dxe4 Ng5 Nf6 d3 exd3 Bxd3 Nc6 O-O e6 Nc3 Be7",
            ),
            (
                "Tennison Gambit, with Ne5",
                "Nf3 d5 e4 dxe4 Ne5 Nf6 Bc4 e6 O-O Qd4 Nxf7 Kxf7",
            ),
            (
                "Réti Opening, with cxd5",
                "Nf3 d5 c4 e6 cxd5 exd5 d4 Nf6 Nc3 c6 Bg5 Be7 e3 Bf5",
            ),
            (
                "Réti Opening, with g3",
                "Nf3 d5 c4 e6 g3 Nf6 Bg2 Be7 O-O O-O b3 c5",
            ),
            (
                "Zukertort Opening, with e3",
                "Nf3 d5 e3 Nf6 c4 e6 Nc3 Be7 d4 O-O Bd3 c5",
            ),
            (
                "Zukertort Opening, with d3",
                "Nf3 d5 d3 Nf6 g3 e6 Bg2 Be7 O-O O-O Nbd2 c5",
            ),
            (
                "Zukertort Opening, with Nc3",
                "Nf3 d5 Nc3 Nf6 d4 e6 Bf4 Bd6 Bxd6 Qxd6 e3 O-O Bd3 c5",
            ),
            (
                "Zukertort Opening, with b3",
                "Nf3 d5 b3 Nf6 Bb2 e6 e3 Be7 Be2 O-O O-O c5",
            ),
        ],
    );
}

#[test]
fn the_replies_to_e3_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "e3-replies",
        "Replies to 1. e3",
        "A00",
        &[
            (
                "Van 't Kruijs Opening, with d4",
                "e3 e5 d4 exd4 exd4 d5 Nf3 Nf6 Bd3 Bd6 O-O O-O",
            ),
            (
                "Van 't Kruijs Opening, with an Early Queen",
                "e3 e5 d4 exd4 Qxd4 Nc6 Qd1 d5 Nf3 Nf6 Be2 Bd6 O-O O-O",
            ),
            (
                "Van 't Kruijs Opening, with b3",
                "e3 e5 b3 d5 Bb2 Bd6 Nf3 Qe7 Be2 Nf6 O-O O-O",
            ),
            (
                "Early Queen, with Bc4",
                "e3 e5 Qh5 Nc6 Bc4 d5 Bb5 Bd6 Bxc6+ bxc6 Nf3 Nf6",
            ),
            (
                "Early Queen, with Bb5 and Qf3",
                "e3 e5 Qh5 Nc6 Bb5 Nf6 Qf3 d5 Bxc6+ bxc6 Ne2 Bd6",
            ),
            (
                "Early Queen, with Bb5 and Qg5",
                "e3 e5 Qh5 Nc6 Bb5 Nf6 Qg5 h6 Qg3 e4 Nc3 d5 Nge2 Bd6",
            ),
            (
                "Van 't Kruijs Opening, with Nf3",
                "e3 e5 Nf3 e4 Nd4 c5 Nb3 d5 d3 exd3 Bxd3 c4",
            ),
            (
                "Van 't Kruijs Opening, with d3",
                "e3 e5 d3 d5 Nf3 Nc6 Be2 Nf6 O-O Bd6",
            ),
            (
                "Van 't Kruijs Opening, with c3",
                "e3 e5 c3 d5 d4 Nc6 Nf3 e4 Nfd2 f5",
            ),
            (
                "Van 't Kruijs Opening, with Bc4",
                "e3 e5 Bc4 d5 Bb3 Nf6 Nf3 e4 Nd4 c5 Ne2 b5 c3 c4 Bc2 Bd6",
            ),
            (
                "Van 't Kruijs Opening, with Bc4 and Bb5",
                "e3 e5 Bc4 d5 Bb5+ c6 Be2 Nf6 d3 Bd6 Nf3 O-O",
            ),
            (
                "Van 't Kruijs Opening, with Nc3",
                "e3 e5 Nc3 Nf6 Nf3 e4 Nd4 d5 d3 exd3 Bxd3 c5",
            ),
            (
                "Van 't Kruijs Opening, with c4",
                "e3 e5 c4 Nf6 Nc3 d5 cxd5 Nxd5 Nf3 Nc6 Bb5 Nxc3 bxc3 Bd6 d3 O-O",
            ),
        ],
    );
}

#[test]
fn the_englund_gambit_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "englund-gambit",
        "Englund Gambit",
        "A40",
        &[
            (
                "Main Line, with Bb4",
                "d4 e5 dxe5 Nc6 Nf3 Qe7 Bf4 Qb4+ Bd2 Qxb2 Nc3 Bb4 Rb1 Qa3 Rb3 Qa5 e4",
            ),
            (
                "Main Line, with Nb4",
                "d4 e5 dxe5 Nc6 Nf3 Qe7 Bf4 Qb4+ Bd2 Qxb2 Nc3 Nb4 Nd4 c5 Rb1 Qa3 Ndb5",
            ),
            (
                "Hartlaub-Charlick Gambit, with f6",
                "d4 e5 dxe5 d6 Nf3 Nc6 Bg5 f6 exf6 Nxf6 Nc3 Be7 e3 O-O Bd3",
            ),
            (
                "Hartlaub-Charlick Gambit, with Be7",
                "d4 e5 dxe5 d6 Nf3 Nc6 Bg5 Be7 Bxe7 Qxe7 exd6 cxd6 Nc3 Nf6 e3",
            ),
            (
                "Hartlaub-Charlick Gambit, with Bg4",
                "d4 e5 dxe5 d6 Nf3 Bg4 Bg5 Qd7 exd6 Bxd6 Nbd2",
            ),
            (
                "Hartlaub-Charlick Gambit, with dxe5",
                "d4 e5 dxe5 d6 Nf3 dxe5 Qxd8+ Kxd8 Nxe5 Be6 Nc3",
            ),
            (
                "Englund Gambit, with Bc5",
                "d4 e5 dxe5 Bc5 Nf3 d6 exd6 Ne7 Nc3 Bxd6 e4 O-O Be3",
            ),
            (
                "Soller Gambit, with fxe5",
                "d4 e5 dxe5 f6 e4 fxe5 Qh5+ g6 Qxe5+ Qe7 Qxh8 Qxe4+ Be2",
            ),
            (
                "Soller Gambit, with Nc6",
                "d4 e5 dxe5 f6 e4 Nc6 Nf3 fxe5 Bc4 Nf6 Ng5 d5 exd5",
            ),
        ],
    );
}

#[test]
fn the_philidor_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "philidor-defense",
        "Philidor Defense",
        "C41",
        &[
            (
                "Exchange, with Nf6",
                "e4 e5 Nf3 d6 d4 exd4 Nxd4 Nf6 Nc3 Be7 Be2 O-O O-O",
            ),
            (
                "Exchange, with Nc6",
                "e4 e5 Nf3 d6 d4 exd4 Nxd4 Nc6 Nc3 Nxd4 Qxd4 Nf6 Bf4 Be7 O-O-O",
            ),
            (
                "Exchange, with c5",
                "e4 e5 Nf3 d6 d4 exd4 Nxd4 c5 Nf3 Nc6 Nc3 Nf6 Bf4 Be7 Qd2 O-O O-O-O",
            ),
            (
                "Bg4, with Nf6 and Qe7",
                "e4 e5 Nf3 d6 d4 Bg4 dxe5 Bxf3 Qxf3 dxe5 Bc4 Nf6 Qb3 Qe7 Qxb7 Qb4+ Qxb4 Bxb4+ Bd2",
            ),
            (
                "Bg4, with Nf6 and Qd7",
                "e4 e5 Nf3 d6 d4 Bg4 dxe5 Bxf3 Qxf3 dxe5 Bc4 Nf6 Qb3 Qd7 Qxb7 Qc6 Bb5 Qxb5 Qxb5+",
            ),
            (
                "Bg4, with Qf6",
                "e4 e5 Nf3 d6 d4 Bg4 dxe5 Bxf3 Qxf3 dxe5 Bc4 Qf6 Qb3 b6 Nc3 c6 Nd5 cxd5 Bb5+ Nc6 exd5",
            ),
            (
                "Bg4, with dxe5",
                "e4 e5 Nf3 d6 d4 Bg4 dxe5 dxe5 Qxd8+ Kxd8 Nxe5 Be6 Nc3",
            ),
            (
                "Bg4, with Nc6",
                "e4 e5 Nf3 d6 d4 Bg4 dxe5 Nc6 exd6 Bxd6 Nc3 Nf6 h3 Bh5 Bb5",
            ),
            (
                "Nc6, with Nce7",
                "e4 e5 Nf3 d6 d4 Nc6 d5 Nce7 c4 Ng6 Nc3 Nf6 Be2 Be7 O-O",
            ),
            (
                "Nc6, with Nd4",
                "e4 e5 Nf3 d6 d4 Nc6 d5 Nd4 Nxd4 exd4 Qxd4 Nf6 Nc3",
            ),
            (
                "Philidor Defense, with f6",
                "e4 e5 Nf3 d6 d4 f6 Bc4 Ne7 dxe5 fxe5 Nxe5 dxe5 Bf7+ Kxf7 Qxd8",
            ),
            (
                "Hanham Variation, with Be7",
                "e4 e5 Nf3 d6 d4 Nd7 Bc4 Be7 dxe5 dxe5 Qd5 Nh6 Bxh6 O-O Be3",
            ),
            (
                "Hanham Variation, with c6",
                "e4 e5 Nf3 d6 d4 Nd7 Bc4 c6 O-O Be7 dxe5 dxe5 Ng5 Bxg5 Qh5 g6 Qxg5",
            ),
            (
                "Hanham Variation, with h6",
                "e4 e5 Nf3 d6 d4 Nd7 Bc4 h6 dxe5 dxe5 Bxf7+ Kxf7 Nxe5+ Nxe5 Qxd8",
            ),
        ],
    );
}

#[test]
fn the_petrovs_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "petrovs-defense",
        "Petrov's Defense",
        "C42",
        &[
            (
                "Classical Attack, with Bd6",
                "e4 e5 Nf3 Nf6 Nxe5 d6 Nf3 Nxe4 d4 d5 Bd3 Bd6 O-O O-O c4 c6 Re1",
            ),
            (
                "Classical Attack, with Be7",
                "e4 e5 Nf3 Nf6 Nxe5 d6 Nf3 Nxe4 d4 d5 Bd3 Be7 O-O O-O c4 Nf6 Nc3",
            ),
            (
                "Classical Attack, with Bf5",
                "e4 e5 Nf3 Nf6 Nxe5 d6 Nf3 Nxe4 d4 d5 Bd3 Bf5 O-O Be7 Re1 O-O c4",
            ),
            (
                "Damiano Variation, with Nf6",
                "e4 e5 Nf3 Nf6 Nxe5 Nxe4 Qe2 Nf6 Nc6+ Be7 Nxd8",
            ),
            (
                "Damiano Variation, with Qe7",
                "e4 e5 Nf3 Nf6 Nxe5 Nxe4 Qe2 Qe7 Qxe4 d6 d4 dxe5 dxe5 Nc6 Bb5 Bd7 Nc3",
            ),
            (
                "Damiano Variation, with d5",
                "e4 e5 Nf3 Nf6 Nxe5 Nxe4 Qe2 d5 d3 Qe7 dxe4 Qxe5 exd5 Qxe2+ Bxe2",
            ),
            (
                "Stafford Gambit, with h5 and Bb6",
                "e4 e5 Nf3 Nf6 Nxe5 Nc6 Nxc6 dxc6 d3 Bc5 Be2 h5 c3 Ng4 d4 Bb6 h3",
            ),
            (
                "Stafford Gambit, with h5 and Qh4",
                "e4 e5 Nf3 Nf6 Nxe5 Nc6 Nxc6 dxc6 d3 Bc5 Be2 h5 c3 Ng4 d4 Qh4 g3 Qf6 Bf3",
            ),
            (
                "Stafford Gambit, with Ng4",
                "e4 e5 Nf3 Nf6 Nxe5 Nc6 Nxc6 dxc6 d3 Bc5 Be2 Ng4 Bxg4 Qh4 Qf3 Qxg4 Qxg4 Bxg4 f3",
            ),
            (
                "Qe7, with Nxe4 and Bg4",
                "e4 e5 Nf3 Nf6 Nxe5 Qe7 d4 d6 Nf3 Nxe4 Be2 Bg4 O-O Nc6 d5 Ne5 Nxe5 Bxe2 Qxe2",
            ),
            (
                "Qe7, with Qxe4+ and Bg4",
                "e4 e5 Nf3 Nf6 Nxe5 Qe7 d4 d6 Nf3 Qxe4+ Be2 Bg4 O-O Nc6 h3 Bh5 Nc3",
            ),
            (
                "Qe7, with Qxe4+ and Be7",
                "e4 e5 Nf3 Nf6 Nxe5 Qe7 d4 d6 Nf3 Qxe4+ Be2 Be7 O-O O-O h3",
            ),
            (
                "Qe7, with Nxe4 at Once",
                "e4 e5 Nf3 Nf6 Nxe5 Qe7 d4 Nxe4 Bd3 Nf6 O-O d6 Nf3",
            ),
            (
                "Petrov's Defense, with Bc5",
                "e4 e5 Nf3 Nf6 Nxe5 Bc5 d4 Bb6 Nc3 d6 Nc4 O-O Nxb6 axb6 Be2",
            ),
        ],
    );
}

#[test]
fn the_vienna_game_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "vienna-game",
        "Vienna Game",
        "C25",
        &[
            (
                "Vienna Gambit, with exf4 and Ng8",
                "e4 e5 Nc3 Nf6 f4 exf4 e5 Ng8 Nf3 d6 d4 dxe5 Qe2 Be7 Qxe5",
            ),
            (
                "Vienna Gambit, with exf4 and Qe7",
                "e4 e5 Nc3 Nf6 f4 exf4 e5 Qe7 Qe2 Ng8 d4 Nc6 Nf3 d6 Nd5 Qd8 Nxc7+ Qxc7 exd6+",
            ),
            (
                "Vienna Gambit, with Nc6",
                "e4 e5 Nc3 Nf6 f4 Nc6 fxe5 Nxe5 d4 Nc6 e5 Ng8 Nf3 d6 Bb5",
            ),
            (
                "Vienna Gambit, with d6 and Nc6",
                "e4 e5 Nc3 Nf6 f4 d6 Nf3 Nc6 Bb5 Bd7 d3 a6 Bxc6 Bxc6 fxe5 dxe5 Nxe5",
            ),
            (
                "Vienna Gambit, with d6 and Bg4",
                "e4 e5 Nc3 Nf6 f4 d6 Nf3 Bg4 h3 Bxf3 Qxf3 Nc6 Bb5",
            ),
            (
                "Vienna Gambit, with d5 and Nxc3",
                "e4 e5 Nc3 Nf6 f4 d5 fxe5 Nxe4 Qf3 Nxc3 bxc3 Nc6 d4 Be7 Bd3 O-O Ne2",
            ),
            (
                "Vienna Gambit, with d5 and Nc6",
                "e4 e5 Nc3 Nf6 f4 d5 fxe5 Nxe4 Qf3 Nc6 Bb5 Nxc3 dxc3 Qh4+ g3 Qe4+ Qxe4 dxe4 Ne2",
            ),
            (
                "Vienna Gambit, with Nc6 first and Bg4",
                "e4 e5 Nc3 Nc6 f4 exf4 Nf3 d6 d4 Bg4 Bxf4 Nf6 Bb5 Be7 h3 Bxf3 Qxf3",
            ),
            (
                "Vienna Gambit, with Nc6 first and Bxf3",
                "e4 e5 Nc3 Nc6 f4 exf4 Nf3 d6 d4 Bg4 Bxf4 Bxf3 gxf3 Nf6 Qd2",
            ),
            (
                "Vienna Gambit, with Nc6 first and g5",
                "e4 e5 Nc3 Nc6 f4 exf4 Nf3 g5 g3 fxg3 hxg3 Bg7 d4 h6 Be3",
            ),
            (
                "Vienna Gambit, with Nc6 first, Nf6 and Bb4",
                "e4 e5 Nc3 Nc6 f4 exf4 Nf3 Nf6 d4 Bb4 Bd3 O-O O-O Bxc3 bxc3 d6 Bxf4",
            ),
            (
                "Vienna Gambit, with Nc6 first, Nf6 and d5",
                "e4 e5 Nc3 Nc6 f4 exf4 Nf3 Nf6 d4 d5 exd5 Nxd5 Nxd5 Qxd5 Bxf4",
            ),
            (
                "Vienna Gambit, with Nc6 first, exf4 and Bc5",
                "e4 e5 Nc3 Nc6 f4 exf4 Nf3 Bc5 d4 Bb6 Bxf4 d6 Bb5 Bd7 Qd2",
            ),
            (
                "Vienna Gambit, with Nc6 first, Bc5 and Bb4",
                "e4 e5 Nc3 Nc6 f4 exf4 Nf3 Bc5 d4 Bb4 Bd3 Bxc3+ bxc3 d6 Bxf4",
            ),
            (
                "Vienna Gambit, with Nc6 first and d6",
                "e4 e5 Nc3 Nc6 f4 d6 Nf3 Bg4 Bb5 a6 Bxc6+ bxc6 fxe5 dxe5 h3 Bxf3 Qxf3",
            ),
            (
                "Vienna Gambit, with Nc6 first and Bc5",
                "e4 e5 Nc3 Nc6 f4 Bc5 Nf3 d6 Na4 Bb6 Nxb6 axb6 Bb5 Bd7 d3",
            ),
            (
                "Vienna Gambit, with both knights and Ng6",
                "e4 e5 Nc3 Nc6 f4 Nf6 fxe5 Nxe5 d4 Ng6 e5 Ng8 Nf3 d6 Bc4 dxe5 Qe2",
            ),
            (
                "Vienna Gambit, with Nc6 first and Bb4",
                "e4 e5 Nc3 Nc6 f4 Bb4 Nf3 d6 Bb5 Bd7 d3 Nf6 O-O",
            ),
            (
                "Bc5, with Nc6",
                "e4 e5 Nc3 Bc5 Nf3 Nc6 Nxe5 Nxe5 d4 Bxd4 Qxd4 d6 Be3",
            ),
            (
                "Bc5, with d6",
                "e4 e5 Nc3 Bc5 Nf3 d6 d4 exd4 Nxd4 Nf6 Bg5 h6 Bh4 O-O Be2",
            ),
            ("Bc5, with Nf6", "e4 e5 Nc3 Bc5 Nf3 Nf6 Nxe5 d6 Nf3 O-O d3"),
            (
                "d6, with Nf6",
                "e4 e5 Nc3 d6 Nf3 Nf6 d4 exd4 Nxd4 Be7 Be2 O-O O-O",
            ),
            (
                "d6, with Nc6",
                "e4 e5 Nc3 d6 Nf3 Nc6 d4 exd4 Nxd4 Nxd4 Qxd4 Nf6 Bg5 Be7 O-O-O",
            ),
        ],
    );
}

#[test]
fn the_bishops_opening_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "bishops-opening",
        "Bishop's Opening",
        "C23",
        &[
            (
                "Nf6, with Bc5 and d6",
                "e4 e5 Bc4 Nf6 d3 Bc5 Nf3 d6 O-O O-O c3 Nc6 Nbd2 a6 Bb3",
            ),
            (
                "Nf6, with Bc5 and Bg4",
                "e4 e5 Bc4 Nf6 d3 Bc5 Nf3 d6 O-O Bg4 h3 Bh5 c3 Nc6 Nbd2",
            ),
            (
                "Nf6, with Nc6 and d6",
                "e4 e5 Bc4 Nf6 d3 Nc6 Nf3 d6 Ng5 d5 exd5 Na5 Bb5+ c6 dxc6 bxc6 Ba4 h6 Nf3",
            ),
            (
                "Nf6, with Nc6 and h6",
                "e4 e5 Bc4 Nf6 d3 Nc6 Nf3 h6 O-O Bc5 c3 d6 Re1",
            ),
            (
                "Nf6, with d5",
                "e4 e5 Bc4 Nf6 d3 d5 exd5 Nxd5 Nf3 Nc6 O-O Bg4 Re1 Be7 h3 Bh5 g4 Bg6 Nxe5",
            ),
            ("Nf6, with c6", "e4 e5 Bc4 Nf6 d3 c6 Nf3 d5 Bb3 Bd6 Nc3"),
            ("Nc6, with Nf6", "e4 e5 Bc4 Nc6 Nf3 Nf6 d3 Be7 O-O O-O Re1"),
            (
                "Nc6, with Bc5",
                "e4 e5 Bc4 Nc6 Nf3 Bc5 O-O Nf6 d3 O-O c3 d6 Nbd2",
            ),
            (
                "Bc5, with d6 and Bg4",
                "e4 e5 Bc4 Bc5 Nf3 d6 c3 Bg4 d4 exd4 cxd4 Bb6 Nc3",
            ),
            (
                "Bc5, with d6 and Nf6",
                "e4 e5 Bc4 Bc5 Nf3 d6 c3 Nf6 d4 exd4 cxd4 Bb4+ Nbd2 O-O O-O",
            ),
            (
                "Bc5, with Nf6 and O-O",
                "e4 e5 Bc4 Bc5 Nf3 Nf6 Nxe5 O-O d4 Be7 Nc3 d6 Nf3",
            ),
            (
                "Bc5, with Nf6 and Nxe4",
                "e4 e5 Bc4 Bc5 Nf3 Nf6 Nxe5 Nxe4 Bxf7+ Kf8 d4 Bb6 Bb3",
            ),
            (
                "d6, with h6",
                "e4 e5 Bc4 d6 Nf3 h6 d4 exd4 Nxd4 Nf6 Nc3 Be7 O-O",
            ),
            (
                "d6, with Be7",
                "e4 e5 Bc4 d6 Nf3 Be7 d4 exd4 Nxd4 Nf6 Nc3 O-O O-O",
            ),
            (
                "d6, with Bg4",
                "e4 e5 Bc4 d6 Nf3 Bg4 h3 Bxf3 Qxf3 Nf6 Qb3 Nc6 Bxf7+ Ke7 Qe6#",
            ),
            (
                "d6, with Be6",
                "e4 e5 Bc4 d6 Nf3 Be6 Bxe6 fxe6 d4 exd4 Nxd4 Qd7 Nc3 Nf6 O-O",
            ),
            (
                "Bishop's Opening, with Qf6",
                "e4 e5 Bc4 Qf6 Nf3 Bc5 Nc3 c6 O-O d6 d4 exd4 e5",
            ),
            (
                "Bishop's Opening, with Qh4",
                "e4 e5 Bc4 Qh4 Qe2 Bc5 Nf3 Qe7 c3 d6 d4",
            ),
        ],
    );
}

#[test]
fn the_kings_gambit_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "kings-gambit",
        "King's Gambit",
        "C30",
        &[
            (
                "Accepted, with Nc6 and d5",
                "e4 e5 f4 exf4 Nf3 Nc6 d4 d5 exd5 Qxd5 Nc3 Bb4 Bd3 Bg4 O-O Bxc3 bxc3",
            ),
            (
                "Accepted, with Nc6 and d6",
                "e4 e5 f4 exf4 Nf3 Nc6 d4 d6 Bxf4 Bg4 Nc3 Nf6 Be2 Be7 d5",
            ),
            (
                "Accepted, with g5 and h5",
                "e4 e5 f4 exf4 Nf3 g5 h4 g4 Ne5 h5 Bc4 Nh6 d4 d6 Nd3",
            ),
            (
                "Accepted, with g5, d6 and Nf6",
                "e4 e5 f4 exf4 Nf3 g5 h4 g4 Ne5 d6 Nxg4 Nf6 Nxf6+ Qxf6 Nc3",
            ),
            (
                "Accepted, with g5, d6 and Bxg4",
                "e4 e5 f4 exf4 Nf3 g5 h4 g4 Ne5 d6 Nxg4 Bxg4 Qxg4 Nf6 Qxf4",
            ),
            (
                "Accepted, with g5 and f6",
                "e4 e5 f4 exf4 Nf3 g5 h4 f6 Nxg5 fxg5 Qh5+ Ke7 Qxg5+ Nf6 e5 Kf7 exf6",
            ),
            (
                "Accepted, with d6 and g5",
                "e4 e5 f4 exf4 Nf3 d6 d4 g5 h4 g4 Ng1 Bh6 Nc3 Nc6 Nge2",
            ),
            (
                "Accepted, with d6 and Nf6",
                "e4 e5 f4 exf4 Nf3 d6 d4 Nf6 Nc3 Be7 Bxf4 O-O Bd3",
            ),
            (
                "Accepted, with d6 and Bg4",
                "e4 e5 f4 exf4 Nf3 d6 d4 Bg4 Bxf4 Bxf3 Qxf3 Nc6 Bb5 a6 Bxc6+ bxc6 O-O",
            ),
            (
                "Accepted, with d5 and Nf6",
                "e4 e5 f4 exf4 Nf3 d5 exd5 Nf6 c4 c6 d4 cxd5 c5 Nc6 Bxf4 Be7 Nc3 O-O Be2",
            ),
            (
                "Accepted, with d5 and Qxd5",
                "e4 e5 f4 exf4 Nf3 d5 exd5 Qxd5 Nc3 Qe6+ Be2 Bd6 O-O",
            ),
            (
                "Accepted, with Nf6",
                "e4 e5 f4 exf4 Nf3 Nf6 e5 Nd5 c4 Nb6 d4 d6 exd6 Bxd6 c5",
            ),
            (
                "Accepted, with Be7",
                "e4 e5 f4 exf4 Nf3 Be7 Bc4 Bh4+ Kf1 d6 d4",
            ),
            (
                "Accepted, with Bc5",
                "e4 e5 f4 exf4 Nf3 Bc5 d4 Bb6 Bxf4 d6 Nc3",
            ),
            (
                "Declined, with Bc5",
                "e4 e5 f4 Bc5 Nf3 d6 c3 Nc6 d4 exd4 cxd4 Bb4+ Nc3",
            ),
            (
                "Declined, with Nc6",
                "e4 e5 f4 Nc6 Nf3 d6 Nc3 Bg4 Bb5 a6 Bxc6+ bxc6 h3 Bxf3 Qxf3",
            ),
            (
                "Declined, with d6",
                "e4 e5 f4 d6 Nf3 Bg4 h3 Bxf3 Qxf3 Nc6 Bb5 a6 Bxc6+ bxc6 fxe5 dxe5 O-O",
            ),
            (
                "Falkbeer Countergambit, with e4",
                "e4 e5 f4 d5 exd5 e4 d3 Nf6 dxe4 Nxe4 Nf3 Bc5 Qe2",
            ),
            (
                "Falkbeer Countergambit, with Qxd5",
                "e4 e5 f4 d5 exd5 Qxd5 Nc3 Qe6 fxe5 Qxe5+ Be2 Nf6 Nf3 Qa5 O-O",
            ),
        ],
    );
}

#[test]
fn the_english_opening_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "english-opening",
        "English Opening",
        "A10",
        &[
            (
                "e5, with d5 and Nxc3",
                "c4 e5 Nc3 Nf6 g3 d5 cxd5 Nxd5 Bg2 Nxc3 bxc3 Nc6 Nf3 Bd6 O-O O-O d3",
            ),
            (
                "e5, with d5 and Be6",
                "c4 e5 Nc3 Nf6 g3 d5 cxd5 Nxd5 Bg2 Be6 Nf3 Nc6 O-O Be7 d4 exd4 Nxd4",
            ),
            (
                "e5, with Nf6 and Bc5",
                "c4 e5 Nc3 Nf6 g3 Bc5 Bg2 O-O e3 c6 Nge2 d5 cxd5 cxd5 d4",
            ),
            (
                "e5, with Nf6 and Bb4",
                "c4 e5 Nc3 Nf6 g3 Bb4 Bg2 Bxc3 bxc3 O-O d3 d6 e4 Nc6 Ne2",
            ),
            (
                "e5, with Nc6 and Bc5",
                "c4 e5 Nc3 Nc6 g3 Nf6 Bg2 Bc5 e3 O-O Nge2 d6 O-O Be6 d4 exd4 exd4 Bb6 d5",
            ),
            (
                "e5, with Bb4 and Nd4",
                "c4 e5 Nc3 Nc6 g3 Nf6 Bg2 Bb4 Nd5 Nxd5 cxd5 Nd4 e3 Nb5 Qa4",
            ),
            (
                "e5, with Bb4 and Ne7",
                "c4 e5 Nc3 Nc6 g3 Nf6 Bg2 Bb4 Nd5 Nxd5 cxd5 Ne7 Nf3 d6 Qa4+ Bd7 Qxb4",
            ),
            ("e5, with d6", "c4 e5 Nc3 d6 g3 Nf6 Bg2 Be7 Nf3 O-O d4"),
            (
                "e5, with Bc5 and d6",
                "c4 e5 Nc3 Bc5 g3 d6 Bg2 Nf6 e3 O-O Nge2 c6 d4",
            ),
            (
                "Nf6, with g6",
                "c4 Nf6 Nc3 g6 g3 Bg7 Bg2 O-O d4 d6 Nf3 Nbd7 O-O e5 e4",
            ),
            (
                "Nf6, with e6 and Nfd7",
                "c4 Nf6 Nc3 e6 e4 d5 e5 Nfd7 cxd5 exd5 d4 c5 Nf3 Nc6 Bb5",
            ),
            (
                "Nf6, with e6 and d4",
                "c4 Nf6 Nc3 e6 e4 d5 e5 d4 exf6 dxc3 bxc3 Qxf6 d4",
            ),
            (
                "Nf6, with e6 and Bb4",
                "c4 Nf6 Nc3 e6 e4 Bb4 e5 Bxc3 dxc3 Ng8 Qg4",
            ),
            (
                "c5, with g6",
                "c4 c5 Nc3 Nc6 g3 g6 Bg2 Bg7 Nf3 Nf6 O-O O-O d4 cxd4 Nxd4 Nxd4 Qxd4 d6 Qd3",
            ),
            (
                "c5, with e6",
                "c4 c5 Nc3 Nc6 g3 Nf6 Bg2 e6 Nf3 d5 cxd5 Nxd5 O-O Be7 d4",
            ),
            (
                "e6, with d5",
                "c4 e6 Nc3 d5 cxd5 exd5 d4 Nf6 Bg5 Be7 e3 O-O Bd3",
            ),
            (
                "d5, with Qd8 and e6",
                "c4 d5 cxd5 Qxd5 Nc3 Qd8 Nf3 Nf6 d4 e6 e4 Be7 Bd3 O-O O-O",
            ),
            (
                "d5, with Qd8 and Bg4",
                "c4 d5 cxd5 Qxd5 Nc3 Qd8 Nf3 Nf6 d4 Bg4 Qb3 Bxf3 gxf3",
            ),
            (
                "d5, with Qa5",
                "c4 d5 cxd5 Qxd5 Nc3 Qa5 Nf3 Nf6 d4 c6 Bd2 Qb6 e4",
            ),
            (
                "d5, with Nf6",
                "c4 d5 cxd5 Nf6 Nf3 Nxd5 e4 Nb6 d4 Bg4 Be2 e6 Nc3",
            ),
            (
                "c6, with d5",
                "c4 c6 Nc3 d5 cxd5 cxd5 d4 Nf6 Bf4 Nc6 e3 Bf5 Nf3 e6 Qb3",
            ),
            (
                "g6, with d6",
                "c4 g6 Nc3 Bg7 g3 d6 Bg2 Nf6 d4 O-O Nf3 c5 O-O Nc6 d5 Na5 Nd2",
            ),
        ],
    );
}

#[test]
fn the_pirc_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsE4,
        "pirc-defense",
        "Pirc Defense",
        "B07",
        &[
            (
                "Classical Variation, with Be2",
                "e4 d6 d4 Nf6 Nc3 g6 Nf3 Bg7 Be2 O-O O-O Bg4 Be3 Nc6 Qd2 e5",
            ),
            (
                "Classical Variation, with Bc4 and Bxd5",
                "e4 d6 d4 Nf6 Nc3 g6 Nf3 Bg7 Bc4 O-O O-O Nxe4 Nxe4 d5 Bxd5 Qxd5 Nc3 Qa5",
            ),
            (
                "Classical Variation, with Bc4 and Bd3",
                "e4 d6 d4 Nf6 Nc3 g6 Nf3 Bg7 Bc4 O-O O-O Nxe4 Nxe4 d5 Bd3 dxe4 Bxe4 Nd7",
            ),
            (
                "Classical Variation, with Bd3",
                "e4 d6 d4 Nf6 Nc3 g6 Nf3 Bg7 Bd3 O-O O-O Bg4 h3 Bxf3 Qxf3 Nc6 Be3 Nd7 Ne2 e5",
            ),
            (
                "Classical Variation, with Be3",
                "e4 d6 d4 Nf6 Nc3 g6 Nf3 Bg7 Be3 O-O Bd3 Nc6 O-O Ng4 Qd2 Nxe3 Qxe3 e5",
            ),
            (
                "Byrne Variation, with Nf3 and Bd3",
                "e4 d6 d4 Nf6 Nc3 g6 Bg5 Bg7 Nf3 O-O Bd3 h6 Bh4 Nc6 O-O e5",
            ),
            (
                "Byrne Variation, with Qd2",
                "e4 d6 d4 Nf6 Nc3 g6 Bg5 Bg7 Qd2 h6 Be3 Ng4 Bf4 Nc6",
            ),
            (
                "Austrian Attack",
                "e4 d6 d4 Nf6 Nc3 g6 f4 Bg7 Nf3 O-O Bd3 Nc6 O-O e5 fxe5 dxe5 d5 Nd4",
            ),
            (
                "Austrian Attack, with e5",
                "e4 d6 d4 Nf6 Nc3 g6 f4 Bg7 e5 Nfd7 Nf3 c5 exd6 O-O",
            ),
            (
                "Nc3, with an Early e5",
                "e4 d6 d4 Nf6 Nc3 g6 e5 dxe5 dxe5 Qxd1+ Nxd1 Nd5 Bc4 Be6",
            ),
            (
                "d4, with Bd3",
                "e4 d6 d4 Nf6 Bd3 g6 Nf3 Bg7 O-O O-O c3 Nbd7 Re1 e5",
            ),
            (
                "d4, with an Early e5",
                "e4 d6 d4 Nf6 e5 dxe5 dxe5 Qxd1+ Kxd1 Ng4 Nh3 Nxe5 Bf4 Nbc6",
            ),
            (
                "Nf3, with d4 and Bg5",
                "e4 d6 Nf3 Nf6 Nc3 g6 d4 Bg7 Bg5 O-O Bc4 Nxe4 Nxe4 d5 Bd3 dxe4 Bxe4 c5",
            ),
            (
                "Nf3, with d4 and Be3",
                "e4 d6 Nf3 Nf6 Nc3 g6 d4 Bg7 Be3 O-O Bd3 Nc6 O-O Ng4 Bg5 Nxd4 Nxd4 Bxd4",
            ),
            (
                "Nf3, with d4 and e5",
                "e4 d6 Nf3 Nf6 Nc3 g6 d4 Bg7 e5 dxe5 dxe5 Qxd1+ Nxd1 Ng4 Bf4 Nc6",
            ),
            (
                "Nf3, with Nc3 and Bc4",
                "e4 d6 Nf3 Nf6 Nc3 g6 Bc4 Bg7 d3 O-O O-O Nc6 h3 Na5 Bb3 Nxb3",
            ),
            (
                "Nf3, with Bc4 and Ng5",
                "e4 d6 Nf3 Nf6 Nc3 g6 Bc4 Bg7 Ng5 O-O Nxf7 Rxf7 Bxf7+ Kxf7",
            ),
            (
                "Nf3, with an Early Bc4",
                "e4 d6 Nf3 Nf6 Bc4 Nxe4 d3 Nf6 Ng5 d5 Bb3 Bg4 f3 Bf5",
            ),
            (
                "Nf3, with an Early e5",
                "e4 d6 Nf3 Nf6 e5 dxe5 Nxe5 Nbd7 Nxd7 Bxd7 d4 e6 Be2 c5",
            ),
            ("Nf3, with d3", "e4 d6 Nf3 Nf6 d3 g6 Be2 Bg7 O-O O-O Nc3 e5"),
            (
                "Bc4, with d3",
                "e4 d6 Bc4 Nf6 d3 g6 Nf3 Bg7 Ng5 O-O O-O h6 Nf3 c5",
            ),
            (
                "Bc4, with Nc3",
                "e4 d6 Bc4 Nf6 Nc3 g6 Nf3 Bg7 O-O O-O d4 Nxe4 Nxe4 d5 Bd3 dxe4 Bxe4 Nd7",
            ),
            (
                "Nc3, with Nf3 and Bc4",
                "e4 d6 Nc3 Nf6 Nf3 g6 Bc4 Bg7 d3 O-O O-O Nc6 Be3 Ng4",
            ),
            (
                "Nf3, with an Early d4",
                "e4 d6 Nf3 Nf6 d4 Nxe4 Bd3 Nf6 O-O g6 Re1 Bg7 c4 O-O",
            ),
            ("An Early d3", "e4 d6 d3 Nf6 Nf3 g6 Be2 Bg7 O-O O-O Nc3 e5"),
            (
                "Early Queen, with Qf3",
                "e4 d6 Qf3 Nf6 Bc4 g6 d3 Bg7 Ne2 O-O O-O Nc6",
            ),
            (
                "Early Queen, with Qh5",
                "e4 d6 Qh5 Nf6 Qf3 g6 Bc4 Bg7 d3 O-O Ne2 Nc6",
            ),
        ],
    );
}

#[test]
fn the_modern_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsE4,
        "modern-defense",
        "Modern Defense",
        "B06",
        &[
            (
                "d4 and Nf3, with Nc3 and Bd3",
                "e4 g6 d4 Bg7 Nf3 d6 Nc3 Nf6 Bd3 O-O Be3 Nc6 O-O Ng4 Qd2 Nxe3 Qxe3 e5",
            ),
            (
                "d4 and Nf3, with Nc3 and e5",
                "e4 g6 d4 Bg7 Nf3 d6 Nc3 Nf6 e5 dxe5 dxe5 Qxd1+ Nxd1 Ng4 Bf4 Nc6",
            ),
            (
                "d4 and Nf3, with Bc4 and Nc3",
                "e4 g6 d4 Bg7 Nf3 d6 Bc4 Nf6 Nc3 O-O O-O Nxe4 Nxe4 d5 Bxd5 Qxd5 Nc3 Qa5",
            ),
            (
                "d4 and Nf3, with Bc4 and an Early O-O",
                "e4 g6 d4 Bg7 Nf3 d6 Bc4 Nf6 O-O Nxe4 Re1 Nf6 Ng5 O-O",
            ),
            (
                "d4 and Nf3, with c3",
                "e4 g6 d4 Bg7 Nf3 d6 c3 Nf6 Bd3 O-O O-O Nbd7 Re1 e5",
            ),
            (
                "d4 and Nf3, with Be3",
                "e4 g6 d4 Bg7 Nf3 d6 Be3 Nf6 Bd3 O-O O-O e5",
            ),
            (
                "d4 and e5, with f4",
                "e4 g6 d4 Bg7 e5 d6 f4 dxe5 fxe5 c5 c3 cxd4 cxd4 Nc6 Nf3 Bg4",
            ),
            (
                "d4 and e5, with Nf3 and dxe5",
                "e4 g6 d4 Bg7 e5 d6 Nf3 dxe5 dxe5 Qxd1+ Kxd1 Bg4 Be2 Nc6 Bf4 O-O-O+",
            ),
            (
                "d4 and e5, with Nf3 and Nxe5",
                "e4 g6 d4 Bg7 e5 d6 Nf3 dxe5 Nxe5 Nd7 Nxd7 Bxd7 c3 e5",
            ),
            (
                "d4 and e5, with exd6",
                "e4 g6 d4 Bg7 e5 d6 exd6 cxd6 Nf3 Nf6 Be2 O-O O-O e6",
            ),
            (
                "d4, with c3 and Bd3",
                "e4 g6 d4 Bg7 c3 d6 Bd3 Nf6 Nf3 O-O O-O Nbd7 Re1 e5",
            ),
            (
                "d4 and Nc3, with f4",
                "e4 g6 d4 Bg7 Nc3 d6 f4 Nf6 Nf3 O-O Bd3 Nc6 O-O e5 fxe5 dxe5 d5 Nd4",
            ),
            ("d4, with Be3", "e4 g6 d4 Bg7 Be3 d6 Bd3 Nf6 Nf3 O-O O-O e5"),
            (
                "d4, with c4",
                "e4 g6 d4 Bg7 c4 d6 Nc3 Nf6 Nf3 O-O Be2 e5 O-O Nc6 d5 Ne7",
            ),
            (
                "Nf3, with d4 and Bg5",
                "e4 g6 Nf3 Bg7 d4 d6 Nc3 Nf6 Bg5 O-O Bc4 Nxe4 Nxe4 d5 Bd3 dxe4 Bxe4 c5",
            ),
            (
                "Nf3, with Ng5 and Qf3",
                "e4 g6 Nf3 Bg7 Bc4 d6 Ng5 e6 Qf3 Qxg5",
            ),
            (
                "Nf3, with Ng5 and d3",
                "e4 g6 Nf3 Bg7 Bc4 d6 Ng5 e6 d3 d5 exd5 exd5 Bb3 h6 Nf3 Ne7",
            ),
            (
                "Nf3, with Bc4 and O-O",
                "e4 g6 Nf3 Bg7 Bc4 d6 O-O Nf6 d3 O-O Nc3 Nc6 h3 Na5 Bb3 Nxb3",
            ),
            ("Bc4, with Qf3", "e4 g6 Bc4 Bg7 Qf3 e6 Nc3 Nc6 Nge2 Ne5"),
            (
                "Bc4, with Nf3 and d4",
                "e4 g6 Bc4 Bg7 Nf3 d6 d4 Nf6 Nc3 O-O O-O Nxe4 Nxe4 d5 Bd3 dxe4 Bxe4 Nd7",
            ),
            (
                "Nc3, with Nf3 and Bc4",
                "e4 g6 Nc3 Bg7 Nf3 d6 Bc4 Nf6 d3 O-O O-O Nc6 Be3 Ng4",
            ),
            (
                "Nf3, with Nc3 and d4",
                "e4 g6 Nf3 Bg7 Nc3 d6 d4 Nf6 Be3 O-O Bd3 Nc6 h3 e5",
            ),
            ("An Early Qf3", "e4 g6 Qf3 Bg7 Bc4 e6 Nc3 Nc6 Nge2 Ne5"),
            (
                "An Early e5",
                "e4 g6 e5 d6 exd6 cxd6 d4 Bg7 Nf3 Nf6 Be2 O-O",
            ),
            (
                "An Early f4",
                "e4 g6 f4 Bg7 Nf3 d6 d4 Nf6 Bd3 O-O O-O Nc6 c3 e5",
            ),
        ],
    );
}

#[test]
fn the_kings_indian_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsD4,
        "kings-indian-defense",
        "King's Indian Defense",
        "E60",
        &[
            (
                "Classical Variation, with O-O",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 e5 O-O Nc6 d5 Ne7 Ne1 Nd7 Nd3 f5",
            ),
            (
                "Classical Variation, with d5",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 e5 d5 a5 O-O Na6 Bg5 h6 Bh4 Qe8",
            ),
            (
                "Classical Variation, with dxe5",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 e5 dxe5 dxe5 Qxd8 Rxd8 Nxe5 Nxe4",
            ),
            (
                "Classical Variation, with Bd3",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Bd3 e5 d5 a5 O-O Na6 a3 Nc5",
            ),
            (
                "Classical Variation, with h3",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O h3 e5 d5 Nh5 Be2 Nf4",
            ),
            (
                "Four Pawns Attack",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 f4 O-O Nf3 c5 d5 e6 Bd3 exd5 cxd5 Re8",
            ),
            (
                "Four Pawns Attack, with e5",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 f4 O-O e5 dxe5 fxe5 Nfd7 Nf3 c5 d5 Nxe5",
            ),
            (
                "Sämisch Variation",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 f3 O-O Be3 c5 d5 e6 Qd2 exd5 cxd5 Re8",
            ),
            (
                "c4 and Nf3, with Bg5",
                "d4 Nf6 c4 g6 Nc3 Bg7 Nf3 O-O Bg5 d6 e3 h6 Bh4 g5 Bg3 Nh5",
            ),
            (
                "c4 and Nc3, with Bg5",
                "d4 Nf6 c4 g6 Nc3 Bg7 Bg5 h6 Bh4 d6 e3 O-O Nf3 g5 Bg3 Nh5",
            ),
            (
                "Fianchetto Variation",
                "d4 Nf6 c4 g6 Nf3 Bg7 g3 O-O Bg2 d6 O-O Nc6 Nc3 e5 d5 Ne7",
            ),
            (
                "c4 and Nf3, with e4",
                "d4 Nf6 c4 g6 Nf3 Bg7 Nc3 O-O e4 d6 Be2 e5 d5 a5 O-O Na6",
            ),
            (
                "London System, with Bd3",
                "d4 Nf6 Bf4 g6 e3 Bg7 Nf3 O-O Bd3 d6 O-O Nbd7 h3 e5",
            ),
            (
                "London System, with Be2",
                "d4 Nf6 Bf4 g6 e3 Bg7 Nf3 O-O Be2 d6 O-O Nh5 Bg5 h6 Bh4 g5 Bg3 Nxg3",
            ),
            (
                "London System, with Nc3",
                "d4 Nf6 Bf4 g6 Nc3 d5 e3 Bg7 Nf3 O-O Be2 c5",
            ),
            (
                "Nf3, with Bf4",
                "d4 Nf6 Nf3 g6 Bf4 Bg7 e3 O-O Bd3 d6 O-O Nbd7 h3 e5",
            ),
            (
                "Nf3, with e3",
                "d4 Nf6 Nf3 g6 e3 Bg7 Bd3 O-O O-O d6 Nbd2 Nbd7 e4 e5",
            ),
            (
                "Nf3, with c4",
                "d4 Nf6 Nf3 g6 c4 Bg7 Nc3 O-O e4 d6 Be2 e5 O-O Nc6 d5 Ne7",
            ),
            (
                "Nc3, with Bf4",
                "d4 Nf6 Nc3 d5 Bf4 g6 e3 Bg7 Nf3 O-O Be2 c5",
            ),
            (
                "Nc3, with Bg5",
                "d4 Nf6 Nc3 d5 Bg5 g6 e3 Bg7 Nf3 O-O Bd3 c5",
            ),
            (
                "Blackmar-Diemer Gambit",
                "d4 Nf6 Nc3 d5 e4 dxe4 f3 exf3 Nxf3 g6 Bc4 Bg7 O-O O-O",
            ),
            (
                "e3, with Bd3",
                "d4 Nf6 e3 g6 Bd3 Bg7 f4 c5 c3 d6 Nf3 O-O O-O Nc6",
            ),
            (
                "e3, with Nf3",
                "d4 Nf6 e3 g6 Nf3 Bg7 Be2 O-O O-O d6 c4 e5 Nc3 Nbd7",
            ),
            (
                "Bg5, with Bxf6",
                "d4 Nf6 Bg5 g6 Bxf6 exf6 e3 d5 Nf3 Bg7 Bd3 O-O O-O f5",
            ),
            (
                "f3, with e4",
                "d4 Nf6 f3 d5 e4 dxe4 Nc3 exf3 Nxf3 g6 Bc4 Bg7 O-O O-O",
            ),
            ("An Early e4", "d4 Nf6 e4 Nxe4 Bd3 d5 Bxe4 dxe4 Nc3 Bf5"),
            (
                "London System, with an Early Nf3",
                "d4 Nf6 Bf4 g6 Nf3 Bg7 e3 O-O Be2 d6 O-O Nh5 Bg5 h6 Bh4 g5 Bg3 Nxg3",
            ),
            (
                "Nf3, with Nc3",
                "d4 Nf6 Nf3 g6 Nc3 d5 Bf4 Bg7 e3 O-O Be2 c5",
            ),
        ],
    );
}

#[test]
fn the_alapin_variation_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "alapin-variation",
        "Sicilian Defense, Alapin",
        "B22",
        &[
            (
                "Main Line, with d5",
                "e4 c5 c3 d5 exd5 Qxd5 d4 Nf6 Nf3 Bg4 Be2 e6 O-O Nc6 h3 Bh5 Be3 cxd4 cxd4 Be7 Nc3",
            ),
            (
                "d5, with Nc6 and Nf6",
                "e4 c5 c3 d5 exd5 Qxd5 d4 Nc6 Nf3 Nf6 Be2 e6 O-O cxd4 cxd4 Be7 Nc3",
            ),
            (
                "d5, with Nc6 and Bg4",
                "e4 c5 c3 d5 exd5 Qxd5 d4 Nc6 Nf3 Bg4 Be2 cxd4 cxd4 e6 Nc3 Bb4 O-O",
            ),
            (
                "d5, with cxd4 and e5",
                "e4 c5 c3 d5 exd5 Qxd5 d4 cxd4 cxd4 Nc6 Nf3 e5 Nc3 Bb4 Bd2 Bxc3 Bxc3 e4 Ne5",
            ),
            (
                "d5, with cxd4 and Bg4",
                "e4 c5 c3 d5 exd5 Qxd5 d4 cxd4 cxd4 Nc6 Nf3 Bg4 Nc3 Bxf3 gxf3 Qxd4 Qxd4 Nxd4 Nb5",
            ),
            (
                "d5, with cxd4 and Nf6",
                "e4 c5 c3 d5 exd5 Qxd5 d4 cxd4 cxd4 Nf6 Nc3 Qa5 Nf3 e6 Bd3 Be7 O-O",
            ),
            (
                "d5, with e6",
                "e4 c5 c3 d5 exd5 Qxd5 d4 e6 Nf3 Nf6 Be2 Be7 O-O O-O Be3 cxd4 cxd4",
            ),
            (
                "d5, with Nf6",
                "e4 c5 c3 d5 exd5 Nf6 c4 e6 dxe6 Bxe6 Nf3 Nc6 Be2",
            ),
            (
                "Nc6, with d5 and Qd8",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 d5 exd5 Qxd5 Nf3 Bg4 Nc3 Qd8 d5 Ne5 Nxe5 Bxd1 Bb5+ Qd7 Bxd7+ Kd8 Nxf7+ Kxd7 Nxd1",
            ),
            (
                "Nc6, with d5 and Qa5",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 d5 exd5 Qxd5 Nf3 Bg4 Nc3 Qa5 d5 O-O-O Bd2",
            ),
            (
                "Nc6, with d5 and Bxf3",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 d5 exd5 Qxd5 Nf3 Bg4 Nc3 Bxf3 gxf3 Qxd4 Qxd4 Nxd4 Nb5",
            ),
            (
                "Nc6, with d5 and e6",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 d5 exd5 Qxd5 Nf3 e6 Nc3 Bb4 Bd3 Nf6 O-O Bxc3 bxc3 O-O Re1",
            ),
            (
                "Nc6, with d5 and e5",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 d5 exd5 Qxd5 Nf3 e5 Nc3 Bb4 Bd2 Bxc3 Bxc3 e4 Ne5",
            ),
            (
                "Nc6, with d5 and Nf6",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 d5 exd5 Qxd5 Nf3 Nf6 Nc3 Qa5 d5 Nb4 a3",
            ),
            (
                "Nc6, with e6 and exd5",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 e6 d5 exd5 exd5 Ne5 Nf3 Nxf3+ Qxf3 d6 Bd3 Nf6 O-O",
            ),
            (
                "Nc6, with e6 and Nce7",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 e6 d5 Nce7 d6 Nc6 Nc3 a6 Nf3",
            ),
            (
                "Nc6, with d6",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 d6 d5 Ne5 f4 Nd7 Nc3 Ngf6 Nf3 g6 e5 dxe5 fxe5",
            ),
            (
                "Nc6, with g6 and Ne5",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 g6 d5 Ne5 f4",
            ),
            (
                "Nc6, with g6 and Nb8",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 g6 d5 Nb8 Qd4 Nf6 e5 Ng8 Nc3",
            ),
            (
                "Nc6, with e5 and Nd4",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 e5 d5 Nd4 Nf3 Nxf3+ Qxf3 Nf6 Be3 d6 Nc3",
            ),
            (
                "Nc6, with e5 and Nce7",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 e5 d5 Nce7 Nc3 Ng6 d6",
            ),
            (
                "Nc6, with Nf6",
                "e4 c5 c3 Nc6 d4 cxd4 cxd4 Nf6 d5 Ne5 f4 Ng6 e5 Ng8 Nf3",
            ),
            (
                "Nc6, with an Early e6",
                "e4 c5 c3 Nc6 d4 e6 d5 exd5 exd5 Ne5 Nf3 Nxf3+ Qxf3 d6 Bd3",
            ),
            (
                "Nc6, with an Early d5",
                "e4 c5 c3 Nc6 d4 d5 exd5 Qxd5 Nf3 Bg4 Be2 cxd4 cxd4 e6 Nc3 Bb4 O-O",
            ),
            (
                "e6, with d5 and Qb6",
                "e4 c5 c3 e6 d4 d5 e5 Nc6 Nf3 Qb6 Be2 Bd7 O-O Nge7 Na3",
            ),
            (
                "e6, with cxd4 and d5",
                "e4 c5 c3 e6 d4 cxd4 cxd4 d5 e5 Nc6 Nf3 Nge7 Bd3 Nf5 Bxf5 exf5 Nc3",
            ),
            (
                "e6, with cxd4 and Bb4+",
                "e4 c5 c3 e6 d4 cxd4 cxd4 d5 e5 Bb4+ Nc3 Ne7 Nf3 O-O Bd3 Nbc6 Bxh7+ Kxh7 Ng5+",
            ),
            (
                "e6, with a6",
                "e4 c5 c3 e6 d4 cxd4 cxd4 a6 Nf3 b5 Bd3 Bb7 O-O Nf6 Re1",
            ),
            (
                "e6, with Nf6",
                "e4 c5 c3 e6 d4 cxd4 cxd4 Nf6 Nc3 Bb4 Bd3 O-O Nf3 d5 e5 Ne4 O-O",
            ),
            (
                "e6, with cxd4 and Nc6",
                "e4 c5 c3 e6 d4 cxd4 cxd4 Nc6 d5 exd5 exd5 Ne5 Nf3 Nxf3+ Qxf3 d6 Bd3",
            ),
            (
                "e6, with d6",
                "e4 c5 c3 e6 d4 cxd4 cxd4 d6 Nf3 Nf6 Bd3 Be7 O-O O-O Nc3",
            ),
            (
                "d6, with g6",
                "e4 c5 c3 d6 d4 cxd4 cxd4 Nf6 Nc3 g6 Nf3 Bg7 Be2 O-O O-O",
            ),
            (
                "d6, with Nf6 and e6",
                "e4 c5 c3 d6 d4 cxd4 cxd4 Nf6 Nc3 e6 Nf3 Be7 Bd3 O-O O-O Nc6 a3",
            ),
            (
                "d6, with Nf6 and Nc6",
                "e4 c5 c3 d6 d4 cxd4 cxd4 Nf6 Nc3 Nc6 d5 Ne5 f4 Ng6 Nf3",
            ),
            (
                "d6, with Nf6 and a6",
                "e4 c5 c3 d6 d4 cxd4 cxd4 Nf6 Nc3 a6 Nf3 e6 Bd3 Be7 O-O",
            ),
            (
                "d6, with Nc6",
                "e4 c5 c3 d6 d4 cxd4 cxd4 Nc6 d5 Ne5 f4 Nd7 Nc3",
            ),
            (
                "d6, with e6",
                "e4 c5 c3 d6 d4 cxd4 cxd4 e6 Nf3 Nf6 Bd3 Be7 O-O O-O Nc3",
            ),
            (
                "d6, with an Early Nf6",
                "e4 c5 c3 d6 d4 Nf6 Bd3 cxd4 cxd4 e6 Nf3 Be7 O-O",
            ),
            (
                "Nf6, with d6",
                "e4 c5 c3 Nf6 e5 Nd5 d4 cxd4 cxd4 d6 Nf3 Nc6 Bc4 Nb6 Bb5 dxe5 Nxe5 Bd7 Nxd7 Qxd7 Nc3",
            ),
            (
                "Nf6, with Nc6",
                "e4 c5 c3 Nf6 e5 Nd5 d4 cxd4 cxd4 Nc6 Nf3 e6 Bc4 Nb6 Bb3 d6 exd6 Qxd6 O-O",
            ),
            (
                "Nf6, with e6 and b6",
                "e4 c5 c3 Nf6 e5 Nd5 d4 cxd4 cxd4 e6 Nf3 b6 Bc4 Bb7 O-O Be7 Bxd5",
            ),
            (
                "g6, with Nc6",
                "e4 c5 c3 g6 d4 cxd4 cxd4 Bg7 Nc3 Nc6 d5 Ne5 f4",
            ),
            (
                "g6, with d5",
                "e4 c5 c3 g6 d4 cxd4 cxd4 d5 e5 Nc6 Nc3 Bg7 h3 Nh6 Nf3",
            ),
            ("g6, with Bg7", "e4 c5 c3 g6 d4 Bg7 Nf3 cxd4 cxd4 d6 Nc3"),
            (
                "e5, with Nf6",
                "e4 c5 c3 e5 Nf3 Nc6 Bc4 Nf6 d3 Be7 O-O O-O Re1",
            ),
            (
                "e5, with h6",
                "e4 c5 c3 e5 Nf3 Nc6 Bc4 h6 O-O Nf6 d4 cxd4 cxd4 exd4 e5",
            ),
            (
                "e5, with d6",
                "e4 c5 c3 e5 Nf3 d6 Bc4 Nf6 d4 cxd4 cxd4 exd4 O-O",
            ),
            (
                "Alapin Variation, with a6",
                "e4 c5 c3 a6 d4 cxd4 cxd4 e6 Nf3 b5 Bd3 Bb7 O-O",
            ),
            (
                "Alapin Variation, with b6",
                "e4 c5 c3 b6 d4 cxd4 cxd4 Bb7 Nc3 e6 Nf3 Bb4 Bd3 Nf6 Qe2",
            ),
        ],
    );
}

#[test]
fn the_nimzo_indian_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsD4,
        "nimzo-indian-defense",
        "Nimzo-Indian Defense",
        "E20",
        &[
            (
                "Rubinstein System",
                "d4 Nf6 c4 e6 Nc3 Bb4 e3 O-O Bd3 d5 Nf3 c5 O-O Nc6 a3 Bxc3 bxc3 dxc4 Bxc4 Qc7",
            ),
            (
                "Nf3, with Bg5",
                "d4 Nf6 c4 e6 Nc3 Bb4 Nf3 O-O Bg5 c5 e3 cxd4 exd4 h6 Bh4 d5 Bd3 dxc4 Bxc4 Nc6",
            ),
            (
                "Nf3, with a3",
                "d4 Nf6 c4 e6 Nc3 Bb4 Nf3 O-O a3 Bxc3+ bxc3 c5 e3 b6 Bd3 Bb7 O-O d6",
            ),
            (
                "Nf3, with g3",
                "d4 Nf6 c4 e6 Nc3 Bb4 Nf3 O-O g3 d5 Bg2 dxc4 O-O Nc6 a3 Be7",
            ),
            (
                "Nf3, with Qc2",
                "d4 Nf6 c4 e6 Nc3 Bb4 Nf3 O-O Qc2 d5 a3 Bxc3+ Qxc3 b6 Bg5 Bb7",
            ),
            (
                "Nf3, with Bd2 and g3",
                "d4 Nf6 c4 e6 Nc3 Bb4 Nf3 O-O Bd2 b6 g3 Bb7 Bg2 d5",
            ),
            (
                "Bd2, with Nf3 and e3",
                "d4 Nf6 c4 e6 Nc3 Bb4 Bd2 O-O Nf3 b6 e3 Bb7 Bd3 d5 cxd5 exd5 O-O Bd6",
            ),
            (
                "Bd2, with an Early e3",
                "d4 Nf6 c4 e6 Nc3 Bb4 Bd2 O-O e3 b6 Nf3 Bb7 Bd3 d5",
            ),
            (
                "Bd2, with a3",
                "d4 Nf6 c4 e6 Nc3 Bb4 Bd2 O-O a3 Bxc3 Bxc3 Ne4 Qc2 Nxc3 Qxc3 b6 Nf3 Bb7",
            ),
            (
                "Bd2, with e4",
                "d4 Nf6 c4 e6 Nc3 Bb4 Bd2 O-O e4 Bxc3 Bxc3 Nxe4",
            ),
            (
                "Leningrad Variation",
                "d4 Nf6 c4 e6 Nc3 Bb4 Bg5 h6 Bh4 c5 e3 cxd4 exd4 O-O Nf3 d5 Bd3 dxc4 Bxc4 Nc6",
            ),
            (
                "Leningrad Variation, with Bxf6",
                "d4 Nf6 c4 e6 Nc3 Bb4 Bg5 h6 Bxf6 Qxf6 e3 c5 Nf3 O-O Bd3 d6",
            ),
            (
                "Leningrad Variation, with d5",
                "d4 Nf6 c4 e6 Nc3 Bb4 Bg5 h6 Bh4 c5 d5 d6 e3 Bxc3+ bxc3 e5",
            ),
            (
                "Sämisch Variation",
                "d4 Nf6 c4 e6 Nc3 Bb4 a3 Bxc3+ bxc3 c5 e3 b6 Bd3 Bb7 f3 Nc6 Ne2 O-O",
            ),
            (
                "Sämisch Variation, with Nf3",
                "d4 Nf6 c4 e6 Nc3 Bb4 a3 Bxc3+ bxc3 c5 Nf3 O-O e3 b6 Bd3 Bb7",
            ),
            (
                "Classical Variation",
                "d4 Nf6 c4 e6 Nc3 Bb4 Qc2 O-O a3 Bxc3+ Qxc3 b6 Bg5 Bb7 e3 d6 Nf3 Nbd7",
            ),
            (
                "Classical Variation, with e4",
                "d4 Nf6 c4 e6 Nc3 Bb4 Qc2 O-O e4 d5 e5 Ne4 Bd3 c5 Nf3 cxd4 Nxd4 Nd7",
            ),
            (
                "Classical Variation, with Bg5",
                "d4 Nf6 c4 e6 Nc3 Bb4 Qc2 O-O Bg5 h6 Bh4 c5 dxc5 Na6 a3 Bxc3+ Qxc3 Nxc5",
            ),
            (
                "Classical Variation, with e3",
                "d4 Nf6 c4 e6 Nc3 Bb4 Qc2 O-O e3 d5 Nf3 c5 dxc5 Bxc5",
            ),
            (
                "Spielmann Variation, with a3",
                "d4 Nf6 c4 e6 Nc3 Bb4 Qb3 c5 a3 Bxc3+ Qxc3 cxd4 Qxd4 Nc6 Qd1 d5",
            ),
            (
                "Spielmann Variation, with dxc5",
                "d4 Nf6 c4 e6 Nc3 Bb4 Qb3 c5 dxc5 Nc6 Nf3 Ne4 Bd2 Nxc5 Qc2 O-O",
            ),
            (
                "e4, with Qg4",
                "d4 Nf6 c4 e6 Nc3 Bb4 e4 Nxe4 Qg4 Nxc3 bxc3 Bxc3+ Kd1 Qf6",
            ),
            (
                "e4, with Qc2",
                "d4 Nf6 c4 e6 Nc3 Bb4 e4 Nxe4 Qc2 Nxc3 bxc3 Be7 Nf3 b6 Bd3 Bb7",
            ),
            (
                "e4, with Bd2",
                "d4 Nf6 c4 e6 Nc3 Bb4 e4 Nxe4 Bd2 Nxd2 Qxd2 O-O Nf3 b6 Bd3 Bb7",
            ),
            (
                "f3, with a3",
                "d4 Nf6 c4 e6 Nc3 Bb4 f3 d5 a3 Bxc3+ bxc3 c5 e3 O-O cxd5 exd5",
            ),
            (
                "f3, with Bg5",
                "d4 Nf6 c4 e6 Nc3 Bb4 f3 d5 Bg5 h6 Bxf6 Qxf6",
            ),
            (
                "Nimzo-Indian Defense, with Bf4",
                "d4 Nf6 c4 e6 Nc3 Bb4 Bf4 O-O e3 d5 Nf3 c5 dxc5 Nc6",
            ),
            (
                "Bogo-Indian, with Bd2",
                "d4 Nf6 c4 e6 Nf3 Bb4+ Bd2 Bxd2+ Qxd2 O-O Nc3 d5 e3 b6 Be2 Bb7 O-O Nbd7",
            ),
            (
                "Bogo-Indian, with Nbd2",
                "d4 Nf6 c4 e6 Nf3 Bb4+ Nbd2 O-O a3 Bxd2+ Bxd2 b6 e3 Bb7 Bd3 d6 O-O Nbd7",
            ),
            (
                "Early a3",
                "d4 Nf6 c4 e6 a3 d5 Nc3 Be7 Nf3 O-O Bf4 c5 dxc5 Bxc5 e3 Nc6",
            ),
            (
                "Early e3",
                "d4 Nf6 c4 e6 e3 Bb4+ Bd2 Bxd2+ Qxd2 O-O Nf3 d5 Nc3 b6",
            ),
            (
                "Early g3",
                "d4 Nf6 c4 e6 g3 Bb4+ Bd2 Bxd2+ Qxd2 d5 Bg2 O-O Nf3 Nbd7 O-O c6",
            ),
            ("Early Bf4", "d4 Nf6 c4 e6 Bf4 Bb4+ Nc3 O-O e3 d5 Nf3 c5"),
            ("Early d5", "d4 Nf6 c4 e6 d5 exd5 cxd5 Bb4+ Nc3 O-O"),
            (
                "London System, with Nf3",
                "d4 Nf6 Bf4 e6 e3 d5 Nf3 Bd6 Bg3 O-O Bd3 c5 c3 Nc6 Nbd2 b6",
            ),
            (
                "London System, with Bd3",
                "d4 Nf6 Bf4 e6 e3 d5 Bd3 Bd6 Bg3 O-O f4 c5",
            ),
            (
                "London System, with Nc3",
                "d4 Nf6 Bf4 e6 Nc3 d5 e3 Bd6 Bg3 O-O Nf3 c5",
            ),
            (
                "Colle System",
                "d4 Nf6 Nf3 e6 e3 d5 Bd3 Bd6 O-O O-O Nbd2 c5 c3 Nc6 dxc5 Bxc5 e4 Qc7",
            ),
            (
                "Nf3, with an Early Bf4",
                "d4 Nf6 Nf3 e6 Bf4 d5 e3 Bd6 Bg3 O-O Bd3 c5",
            ),
            (
                "Torre Attack",
                "d4 Nf6 Nf3 e6 Bg5 d5 e3 Be7 Bd3 O-O Nbd2 c5 c3 Nc6",
            ),
            (
                "Nf3, with an Early g3",
                "d4 Nf6 Nf3 e6 g3 d5 Bg2 Be7 O-O O-O c4 dxc4 Qc2 a6",
            ),
            (
                "Early Nc3, with Bf4",
                "d4 Nf6 Nc3 d5 Bf4 e6 e3 Bd6 Nf3 O-O Bd3 c5",
            ),
            (
                "Early Nc3, with Nf3",
                "d4 Nf6 Nc3 d5 Nf3 e6 Bg5 Be7 e3 O-O Bd3 c5",
            ),
            (
                "Early Nc3, with Bg5 and Bh4",
                "d4 Nf6 Nc3 d5 Bg5 h6 Bh4 e6 e3 Be7 Nf3 O-O Bd3 c5",
            ),
            (
                "Early Nc3, with Bg5 and Bxf6",
                "d4 Nf6 Nc3 d5 Bg5 h6 Bxf6 exf6 e3 Bb4 Bd3 O-O Ne2 c6",
            ),
            (
                "Blackmar-Diemer Gambit",
                "d4 Nf6 Nc3 d5 e4 dxe4 f3 exf3 Nxf3 e6 Bg5 Be7 Bd3 Nc6",
            ),
            (
                "Early Nc3, with e4 and Bg5",
                "d4 Nf6 Nc3 d5 e4 dxe4 Bg5 h6 Bxf6 exf6",
            ),
            (
                "e3, with Bd3 and Nf3",
                "d4 Nf6 e3 e6 Bd3 d5 Nf3 Bd6 O-O O-O Nbd2 c5 c3 Nc6 dxc5 Bxc5 e4 Qc7",
            ),
            ("Stonewall Attack", "d4 Nf6 e3 e6 f4 d5 Nf3 c5 Bd3 Nc6"),
            (
                "Trompowsky Attack, with e3",
                "d4 Nf6 Bg5 e6 e3 h6 Bh4 d5 Nf3 Be7 Bd3 O-O",
            ),
            (
                "Trompowsky Attack, with Bxf6",
                "d4 Nf6 Bg5 e6 Bxf6 Qxf6 e4 d5 e5 Qd8",
            ),
            (
                "d5 on Move 2, with c4",
                "d4 Nf6 d5 e6 c4 exd5 cxd5 Bb4+ Nc3 O-O",
            ),
            (
                "d5 on Move 2, with dxe6",
                "d4 Nf6 d5 e6 dxe6 dxe6 Qxd8+ Kxd8 Nf3 Ke8",
            ),
            (
                "f3 on Move 2",
                "d4 Nf6 f3 d5 e4 dxe4 Nc3 exf3 Nxf3 e6 Bd3 Nc6",
            ),
            ("e4 on Move 2", "d4 Nf6 e4 Nxe4 Bd3 d5 Nf3 Bf5 O-O e6"),
        ],
    );
}

#[test]
fn the_dutch_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsD4,
        "dutch-defense",
        "Dutch Defense",
        "A80",
        &[
            (
                "Stonewall Variation",
                "d4 f5 c4 Nf6 g3 e6 Bg2 d5 Nf3 c6 O-O Bd6 b3 Qe7 Bb2 O-O Nbd2 Ne4",
            ),
            (
                "Stonewall, with c4 and e3",
                "d4 f5 c4 Nf6 Nc3 e6 e3 d5 Nf3 c6 Bd3 Bd6 O-O O-O Qc2 Ne4",
            ),
            (
                "c4 and Nc3, with Nf3",
                "d4 f5 c4 Nf6 Nc3 e6 Nf3 Bb4 e3 O-O Bd3 b6 O-O Bb7 Qc2 Bxc3 bxc3 Ne4",
            ),
            (
                "c4 and Nc3, with Bd2",
                "d4 f5 c4 Nf6 Nc3 e6 Nf3 Bb4 Bd2 O-O e3 b6 Bd3 Bb7 O-O Bxc3 Bxc3 Ne4",
            ),
            (
                "c4 and Nc3, with Bg5",
                "d4 f5 c4 Nf6 Nc3 e6 Bg5 Be7 e3 O-O Nf3 b6 Bd3 Bb7 O-O Ne4 Bxe7 Qxe7",
            ),
            (
                "c4 and Nc3, with Bxf6",
                "d4 f5 c4 Nf6 Nc3 e6 Bg5 Be7 Bxf6 Bxf6 Nf3 O-O e3 d6 Bd3 Nc6 O-O e5",
            ),
            (
                "c4 and Nc3, with Bf4",
                "d4 f5 c4 Nf6 Nc3 e6 Bf4 Bb4 e3 O-O Nf3 b6 Bd3 Bb7 O-O Bxc3 bxc3 Ne4",
            ),
            (
                "Stonewall, with c4 and Nf3",
                "d4 f5 c4 Nf6 Nf3 e6 e3 d5 Nc3 c6 Bd3 Bd6 O-O O-O b3 Ne4",
            ),
            (
                "Stonewall, with c4 and an Early e3",
                "d4 f5 c4 Nf6 e3 e6 Nc3 d5 Nf3 c6 Bd3 Bd6 O-O O-O",
            ),
            (
                "London System, with Nf3",
                "d4 f5 Bf4 Nf6 e3 e6 Nf3 Be7 Be2 O-O O-O b6 c4 Bb7 Nc3 Ne4",
            ),
            (
                "London System, with Bd3",
                "d4 f5 Bf4 Nf6 e3 e6 Bd3 Be7 Nf3 O-O O-O b6 Nbd2 Bb7 c4 Nh5",
            ),
            (
                "London System, with Nc3",
                "d4 f5 Bf4 Nf6 Nc3 e6 e3 Bb4 Nf3 O-O Bd3 Bxc3+ bxc3 b6 O-O Bb7",
            ),
            (
                "Nf3, with Bf4",
                "d4 f5 Nf3 Nf6 Bf4 e6 e3 Be7 Bd3 O-O O-O b6 c4 Bb7 Nc3 Ne4",
            ),
            (
                "Stonewall, with Nf3 and e3",
                "d4 f5 Nf3 Nf6 e3 e6 Bd3 d5 O-O Bd6 c4 c6 b3 Qe7 Bb2 O-O",
            ),
            (
                "Nf3, with Bg5",
                "d4 f5 Nf3 Nf6 Bg5 e6 e3 Be7 Bd3 O-O O-O b6 Nbd2 Bb7 c4 Ne4",
            ),
            (
                "Nf3, with Bg5 and Bxf6",
                "d4 f5 Nf3 Nf6 Bg5 e6 Bxf6 Qxf6 e3 b6 Bd3 Bb7 O-O Be7 Nbd2 O-O",
            ),
            (
                "Nf3, with Nc3",
                "d4 f5 Nf3 Nf6 Nc3 e6 Bg5 Bb4 e3 O-O Bd3 Bxc3+ bxc3 h6 Bxf6 Qxf6",
            ),
            (
                "Stonewall, with Nf3 and g3",
                "d4 f5 Nf3 Nf6 g3 e6 Bg2 d5 O-O Bd6 c4 c6 Nc3 O-O",
            ),
            (
                "Stonewall, with e3 and Bd3",
                "d4 f5 e3 Nf6 Bd3 e6 Nf3 d5 O-O Bd6 c4 c6 Nc3 O-O b3 Ne4",
            ),
            (
                "Stonewall, with e3 and Nf3",
                "d4 f5 e3 Nf6 Nf3 e6 c4 d5 Nc3 c6 Bd3 Bd6 O-O O-O",
            ),
            (
                "White's Stonewall, with e3 and f4",
                "d4 f5 e3 Nf6 f4 e6 Nf3 b6 Bd3 Bb7 O-O c5 c3 Be7 Nbd2 O-O",
            ),
            (
                "White's Stonewall, with an Early f4",
                "d4 f5 f4 Nf6 Nf3 e6 e3 b6 Bd3 Bb7 O-O c5",
            ),
            (
                "Nc3, with Bg5",
                "d4 f5 Nc3 Nf6 Bg5 d5 Bxf6 exf6 e3 Be6 Bd3 Qd7 Nf3 g6 O-O Bd6",
            ),
            (
                "Nc3, with Bf4",
                "d4 f5 Nc3 Nf6 Bf4 e6 e3 Bb4 Nf3 O-O Bd3 Bxc3+ bxc3 b6 O-O Bb7",
            ),
            (
                "Nc3, with e4",
                "d4 f5 Nc3 Nf6 e4 fxe4 Bg5 g6 Bxf6 exf6 Nxe4 d5 Ng3 Bg7",
            ),
            (
                "Staunton Gambit",
                "d4 f5 e4 fxe4 Nc3 Nf6 Bg5 g6 Bxf6 exf6 Nxe4 d5 Ng3 Bg7 Nf3 O-O",
            ),
            (
                "Staunton Gambit, with Nc3 and f3",
                "d4 f5 e4 fxe4 Nc3 Nf6 f3 d5 fxe4 dxe4 Bg5 Bf5 Nge2 e6 Ng3 Be7",
            ),
            (
                "Staunton Gambit, with an Early f3",
                "d4 f5 e4 fxe4 f3 d5 fxe4 dxe4 Nc3 Nf6 Bg5 Bf5 Nge2 e6",
            ),
            (
                "Staunton Gambit, with Qh5+ and Qe5",
                "d4 f5 e4 fxe4 Qh5+ g6 Qe5 Nf6 Nc3 Nc6 Qf4 Nxd4",
            ),
            (
                "Staunton Gambit, with Qh5+ and Qd5",
                "d4 f5 e4 fxe4 Qh5+ g6 Qd5 Nf6 Qe5 Nc6 Qf4 Nxd4",
            ),
            (
                "Bg5, with Bh4 and Bg3",
                "d4 f5 Bg5 h6 Bh4 g5 Bg3 Nf6 e3 d6 h4 Rg8 hxg5 hxg5 Nc3 e6",
            ),
            (
                "Bg5, with Bh4 and e3",
                "d4 f5 Bg5 h6 Bh4 g5 e3 Nf6 Bg3 d6 Nf3 Bg7",
            ),
            (
                "Bg5, with Bh4 and e4",
                "d4 f5 Bg5 h6 Bh4 g5 e4 Nf6 Bg3 fxe4",
            ),
            ("Bg5, with Bf4", "d4 f5 Bg5 h6 Bf4 Nf6 e3 e6 Nf3 g5 Bg3 Bg7"),
            (
                "Bg5, with Bd2",
                "d4 f5 Bg5 h6 Bd2 Nf6 e3 e6 Nf3 b6 Bd3 Bb7 O-O Be7",
            ),
            (
                "Stonewall, with an Early g3",
                "d4 f5 g3 Nf6 Bg2 e6 Nf3 d5 O-O Bd6 c4 c6 Nc3 O-O",
            ),
            ("d5, with c4", "d4 f5 d5 Nf6 c4 e6 Nc3 Bb4 Bd2 O-O Nf3 d6"),
            (
                "d5, with Nc3",
                "d4 f5 d5 Nf6 Nc3 e6 dxe6 dxe6 Qxd8+ Kxd8 Bg5 Be7",
            ),
        ],
    );
}

#[test]
fn the_four_knights_game_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "four-knights-game",
        "Four Knights Game",
        "C47",
        &[
            (
                "Scotch Variation, with Nxd4 and d6",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 exd4 Nxd4 Nxd4 Qxd4 d6 Bg5 Be7 O-O-O O-O f3",
            ),
            (
                "Scotch Variation, with Nxd4 and c5",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 exd4 Nxd4 Nxd4 Qxd4 c5 Qd3 d6 Bf4 Be7 O-O-O",
            ),
            (
                "Scotch Variation, with Bb4",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 exd4 Nxd4 Bb4 Nxc6 bxc6 Bd3 d5 exd5 cxd5 O-O O-O Bg5 c6 Qf3",
            ),
            (
                "Scotch Variation, with Bc5",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 exd4 Nxd4 Bc5 Nxc6 bxc6 Bd3 O-O O-O d6 h3",
            ),
            (
                "Scotch Variation, with a Queen Trade",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 exd4 Nxd4 Bc5 Nxc6 dxc6 Qxd8+ Kxd8 f3",
            ),
            (
                "With d6 and Nd4",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 d6 d5 Nd4 Nxd4 exd4 Qxd4",
            ),
            (
                "With an Early Bb4 and Bxc3",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 Bb4 d5 Bxc3+ bxc3 Ne7 Nxe5",
            ),
            (
                "With an Early Bb4 and Nd4",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 Bb4 d5 Nd4 Nxe5",
            ),
            (
                "With an Early Bb4 and Ne7",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 Bb4 d5 Ne7 Bd3 d6 O-O",
            ),
            (
                "With an Early d5",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 d5 Nxe5 Nxe5 dxe5",
            ),
            (
                "Three Knights, with Bc5 and Bxd4",
                "e4 e5 Nf3 Nc6 Nc3 Bc5 Nxe5 Nxe5 d4 Bxd4 Qxd4 d6 Be3 Nf6 O-O-O",
            ),
            (
                "Three Knights, with Bc5 and Bd6",
                "e4 e5 Nf3 Nc6 Nc3 Bc5 Nxe5 Nxe5 d4 Bd6 dxe5 Bxe5 Bd3 Bxc3+ bxc3 d6 O-O",
            ),
            (
                "Three Knights, with d6",
                "e4 e5 Nf3 Nc6 Nc3 d6 d4 exd4 Nxd4 Nf6 Nxc6 bxc6 Bd3 Be7 O-O",
            ),
            (
                "Three Knights, with Bb4 and Nf6",
                "e4 e5 Nf3 Nc6 Nc3 Bb4 Nd5 Nf6 Nxb4 Nxb4 Nxe5 O-O d3",
            ),
            (
                "Scotch Variation, with Nxd4 and b6",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 exd4 Nxd4 Nxd4 Qxd4 b6 e5 Bc5 Qf4 Ng8 Bc4",
            ),
            (
                "Scotch Variation, with Nxd4 and Be7",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 exd4 Nxd4 Nxd4 Qxd4 Be7 e5 c5 Qf4 Nh5 Qf3",
            ),
            (
                "Three Knights, with Bc5 and Nc6",
                "e4 e5 Nf3 Nc6 Nc3 Bc5 Nxe5 Nxe5 d4 Bxd4 Qxd4 Nc6 Qxg7 Qf6 Qxf6 Nxf6 Bg5",
            ),
            (
                "Three Knights, with Bc5 and Qf6",
                "e4 e5 Nf3 Nc6 Nc3 Bc5 Nxe5 Nxe5 d4 Bxd4 Qxd4 Qf6 Nb5 c6 Nd6+ Ke7 Nf5+",
            ),
            (
                "Three Knights, with Bxf2 and Ng6",
                "e4 e5 Nf3 Nc6 Nc3 Bc5 Nxe5 Bxf2+ Kxf2 Nxe5 d4 Ng6 Be2 d6 Rf1 Nf6 Kg1",
            ),
            (
                "Three Knights, with Bxf2 and Qf6",
                "e4 e5 Nf3 Nc6 Nc3 Bc5 Nxe5 Bxf2+ Kxf2 Nxe5 d4 Qf6+ Kg1 Nc6 e5 Qd8 Bf4",
            ),
            (
                "Three Knights, with Bxf2 and Ng4",
                "e4 e5 Nf3 Nc6 Nc3 Bc5 Nxe5 Bxf2+ Kxf2 Nxe5 d4 Qf6+ Kg1 Ng4 Qd2",
            ),
            (
                "Three Knights, with d6 and Bg4",
                "e4 e5 Nf3 Nc6 Nc3 d6 d4 Bg4 d5 Nd4 Qd3 Nxf3+ gxf3 Bd7 f4",
            ),
            (
                "Three Knights, with Bb4 and Bc5",
                "e4 e5 Nf3 Nc6 Nc3 Bb4 Nd5 Bc5 c3 Nf6 Bc4 O-O d4",
            ),
            (
                "Three Knights, with Bb4 and d6",
                "e4 e5 Nf3 Nc6 Nc3 Bb4 Nd5 d6 c3 Ba5 d4",
            ),
            (
                "Three Knights, with Bb4 and Ba5",
                "e4 e5 Nf3 Nc6 Nc3 Bb4 Nd5 Ba5 c3 Nf6 d4 exd4 b4",
            ),
            (
                "With d6 and Ne7",
                "e4 e5 Nf3 Nc6 Nc3 Nf6 d4 d6 d5 Ne7 Bg5 Ng6 Bb5+ Bd7 Bxd7+ Qxd7 h4",
            ),
        ],
    );
}

#[test]
fn the_jobava_london_system_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "jobava-london",
        "Jobava London System",
        "D00",
        &[
            (
                "Main Line, with Bf5 and h6",
                "d4 d5 Nc3 Nf6 Bf4 Bf5 f3 e6 g4 Bg6 h4 h6 e3 Bd6 Nge2",
            ),
            (
                "With e6 and Bd6",
                "d4 d5 Nc3 Nf6 Bf4 e6 e3 Bd6 Bd3 Bxf4 exf4 O-O Nf3 c5 dxc5 Qa5 O-O Qxc5 Ne5",
            ),
            (
                "With e6 and Bb4",
                "d4 d5 Nc3 Nf6 Bf4 e6 e3 Bb4 Bd3 O-O Ne2 c5 a3 Bxc3+ Nxc3 cxd4 exd4 Nc6 Ne2",
            ),
            (
                "With e6 and c5",
                "d4 d5 Nc3 Nf6 Bf4 e6 e3 c5 Nb5 Na6 c3 Be7 Nf3 O-O Be2",
            ),
            (
                "With e6 and a6",
                "d4 d5 Nc3 Nf6 Bf4 e6 e3 a6 Bd3 c5 dxc5 Bxc5 Nf3 Nc6 O-O",
            ),
            (
                "With Nc6 and Nd7",
                "d4 d5 Nc3 Nf6 Bf4 Nc6 Nb5 e5 Bxe5 Nxe5 dxe5 Nd7 Qxd5 c6 Nd6+ Bxd6 Qxd6",
            ),
            (
                "With Nc6 and Ne4",
                "d4 d5 Nc3 Nf6 Bf4 Nc6 Nb5 e5 Bxe5 Nxe5 dxe5 Ne4 Qxd5 Qxd5 Nxc7+ Kd8 Nxd5",
            ),
            (
                "With Nc6 and Ng4",
                "d4 d5 Nc3 Nf6 Bf4 Nc6 Nb5 e5 Bxe5 Nxe5 dxe5 Ng4 Qxd5 Qxd5 Nxc7+ Kd8 Nxd5",
            ),
            (
                "With Bf5 and h5",
                "d4 d5 Nc3 Nf6 Bf4 Bf5 f3 e6 g4 Bg6 h4 h5 g5 Nfd7 e4 dxe4 fxe4",
            ),
            (
                "With a6 and Bf5",
                "d4 d5 Nc3 Nf6 Bf4 a6 e3 Bf5 Bd3 Bxd3 Qxd3 e6 Nf3 Nbd7 O-O",
            ),
            (
                "With a6 and Nc6",
                "d4 d5 Nc3 Nf6 Bf4 a6 e3 Nc6 Bd3 Bg4 f3 Bh5 Nge2 e6 O-O",
            ),
            (
                "With c6 and Bf5",
                "d4 d5 Nc3 Nf6 Bf4 c6 e3 Bf5 f3 e6 g4 Bg6 h4 h6 Bd3",
            ),
            (
                "With an Early c5",
                "d4 d5 Nc3 Nf6 Bf4 c5 e3 cxd4 exd4 a6 Nf3 Nc6 Bd3 Bg4 Be2 e6 Ne5",
            ),
            (
                "With c5 and Nc6",
                "d4 d5 Nc3 Nf6 Bf4 c5 e3 Nc6 Nb5 e5 dxe5 Qa5+ Qd2",
            ),
            (
                "With an Early Bf5 and e6",
                "d4 d5 Nc3 Bf5 f3 e6 e4 dxe4 fxe4 Bg6 Nf3 Bb4 Bd3 Nf6 O-O",
            ),
            (
                "With an Early Bf5 and Nf6",
                "d4 d5 Nc3 Bf5 f3 Nf6 g4 Bg6 g5 Nfd7 h4 h6 e4",
            ),
            (
                "Pirc Defense, with Ng4",
                "d4 Nf6 Nc3 g6 e4 d6 Be3 Bg7 Qd2 O-O O-O-O Ng4 Bg5",
            ),
            (
                "Pirc Defense, with Nbd7",
                "d4 Nf6 Nc3 g6 e4 d6 Be3 Bg7 Qd2 O-O O-O-O Nbd7 Bh6",
            ),
            (
                "With g6 and Bg7 Too Early",
                "d4 Nf6 Nc3 g6 e4 Bg7 e5 Ng8 Bf4 d6 Nf3 dxe5 Nxe5",
            ),
            (
                "With Bb4 and Castling",
                "d4 Nf6 Nc3 e6 e4 Bb4 e5 Nd5 Qg4 O-O Bh6 g6 Bxf8",
            ),
            (
                "With Bb4 and Ne4",
                "d4 Nf6 Nc3 e6 e4 Bb4 e5 Ne4 Qg4 Nxc3 Qxg7 Rf8 a3 Ba5 b4",
            ),
            (
                "French Defense",
                "d4 Nf6 Nc3 e6 e4 d5 e5 Nfd7 f4 c5 Nf3 Nc6 Be3 cxd4 Nxd4",
            ),
            ("With g6 and Nh5", "d4 Nf6 Nc3 g6 e4 Bg7 e5 Nh5 g4 d6 gxh5"),
            (
                "With Bb4 and g6",
                "d4 Nf6 Nc3 e6 e4 Bb4 e5 Nd5 Qg4 g6 a3 Bxc3+ bxc3",
            ),
            (
                "With an Early Nc6",
                "d4 d5 Nc3 Nc6 Bf4 Bf5 e3 e6 Bd3 Bxd3 Qxd3 Nf6 Nf3",
            ),
            (
                "With an Early e6",
                "d4 d5 Nc3 e6 Bf4 Nf6 e3 Bd6 Bd3 Bxf4 exf4 O-O Nf3",
            ),
            ("With an Early c6", "d4 d5 Nc3 c6 Bf4 Nf6 e3 Bf5 f3"),
            (
                "With e6 First",
                "d4 e6 Nc3 d5 Bf4 Nf6 e3 Bd6 Bd3 Bxf4 exf4 O-O Nf3",
            ),
            (
                "Pirc Defense, with d6 First",
                "d4 d6 Nc3 Nf6 e4 g6 Be3 Bg7 Qd2",
            ),
            (
                "Pirc Defense, with g6 First",
                "d4 g6 Nc3 Bg7 e4 d6 Be3 Nf6 Qd2",
            ),
            ("With c6 First", "d4 c6 Nc3 d5 Bf4 Bf5 f3 e6 e4"),
            ("With Nc6 First", "d4 Nc6 Nc3 d5 Bf4 Bf5 e3"),
        ],
    );
}

#[test]
fn the_stonewall_attack_has_its_lines() {
    assert_opening(
        RegisterGroup::White,
        "stonewall-attack",
        "Stonewall Attack",
        "D00",
        &[
            (
                "Main Line, with Bd6",
                "d4 d5 e3 Nf6 Bd3 e6 f4 c5 c3 Nc6 Nf3 Bd6 O-O O-O Ne5 Qc7 Nd2 b6 Rf3 Bb7 Rh3",
            ),
            (
                "Main Line, with Nxe5",
                "d4 d5 e3 Nf6 Bd3 e6 f4 c5 c3 Nc6 Nf3 Bd6 O-O O-O Ne5 Nxe5 fxe5 Bxe5 dxe5",
            ),
            (
                "With Be7",
                "d4 d5 e3 Nf6 Bd3 e6 f4 Be7 Nf3 O-O O-O c5 c3 Nc6 Ne5 Nxe5 fxe5 Nd7 Qh5 g6 Qh3",
            ),
            (
                "With c5 and Bg4",
                "d4 d5 e3 Nf6 Bd3 c5 c3 Nc6 f4 Bg4 Nf3 e6 h3 Bxf3 Qxf3",
            ),
            (
                "With Nc6 and Bg4",
                "d4 d5 e3 Nf6 Bd3 Nc6 f4 Bg4 Nf3 e6 O-O Bd6 c4 O-O Nc3",
            ),
            (
                "With Nb4",
                "d4 d5 e3 Nf6 Bd3 Nc6 f4 Nb4 Nf3 Nxd3+ cxd3 e6 O-O",
            ),
            (
                "With Nc6 and e6",
                "d4 d5 e3 Nf6 Bd3 Nc6 f4 e6 Nf3 Bd6 O-O O-O c3 Bd7 Ne5",
            ),
            (
                "With an Early Bg4",
                "d4 d5 e3 Nf6 Bd3 Bg4 f3 Bh5 Ne2 e6 Nf4 Bg6 Nxg6 hxg6 c3",
            ),
            (
                "With g6",
                "d4 d5 e3 Nf6 Bd3 g6 f4 Bg7 Nf3 O-O O-O c5 c3 Nc6 Ne5",
            ),
            (
                "With Bf5, e6 and Nc6",
                "d4 d5 e3 Bf5 Bd3 Bxd3 Qxd3 e6 Qb5+ Nc6 Qxb7 Nb4 Qb5+ c6 Qa4",
            ),
            (
                "With Bf5 and Bg6",
                "d4 d5 e3 Bf5 Bd3 Bg6 Nf3 e6 O-O Nf6 Ne5 Nbd7 f4",
            ),
            (
                "With e6 and an Early Bd6",
                "d4 d5 e3 e6 Bd3 Bd6 f4 Nf6 Nf3 c5 c3",
            ),
            (
                "Without d5, with g6",
                "d4 Nf6 e3 g6 Bd3 Bg7 Nf3 O-O O-O d6 e4 Nbd7 c3",
            ),
            ("Without d5, with b6", "d4 Nf6 e3 e6 Bd3 b6 e4 Bb7 Qe2"),
            (
                "Without d5, with c5",
                "d4 Nf6 e3 c5 c3 cxd4 exd4 e6 Bd3 d5 Nf3",
            ),
            ("With e6, c5 and a Late d5", "d4 Nf6 e3 e6 Bd3 c5 c3 d5 f4"),
            (
                "With an Early Nc6 and Bf5",
                "d4 d5 e3 Nc6 f4 Bf5 Nf3 e6 Bb5 Nf6 O-O Be7 Ne5",
            ),
            (
                "With an Early Nc6 and Ne4",
                "d4 d5 e3 Nc6 f4 Nf6 Bd3 Bg4 Nf3 Ne4 c4",
            ),
            (
                "With Bf5, e6 and Nd7",
                "d4 d5 e3 Bf5 Bd3 Bxd3 Qxd3 e6 Qb5+ Nd7 Qxb7 c5 Nf3 Ngf6 Qa6",
            ),
            (
                "With Bf5 and Nf6",
                "d4 d5 e3 Bf5 Bd3 Bxd3 Qxd3 Nf6 Qb5+ Nbd7 Qxb7 c5 Nf3 e6 Qa6",
            ),
            (
                "With Bf5 and Nc6",
                "d4 d5 e3 Bf5 Bd3 Bxd3 Qxd3 Nc6 Nf3 e6 O-O Nf6 c4",
            ),
            (
                "With Bf5, and a Trade on f5",
                "d4 d5 e3 Bf5 Bd3 e6 Bxf5 exf5 Qd3 Qd7 Ne2 Nf6 O-O",
            ),
            (
                "With an Early c5",
                "d4 d5 e3 c5 c3 Nf6 Bd3 e6 f4 Nc6 Nf3 Be7 O-O O-O Ne5",
            ),
            (
                "Without d5, with d6",
                "d4 Nf6 e3 d6 Bd3 g6 e4 Bg7 Nf3 O-O O-O",
            ),
            (
                "With e6 First",
                "d4 e6 e3 d5 Bd3 Nf6 f4 c5 c3 Nc6 Nf3 Bd6 O-O O-O Ne5",
            ),
            ("With c6 First", "d4 c6 e3 d5 Bd3 Nf6 f4 Bg4 Nf3 e6 O-O"),
            (
                "Without d5, with d6 First",
                "d4 d6 e3 Nf6 Bd3 g6 e4 Bg7 Nf3 O-O O-O",
            ),
            (
                "Without d5, with g6 First",
                "d4 g6 e3 Bg7 Bd3 Nf6 Nf3 O-O O-O d6 e4",
            ),
            (
                "With Nc6 First",
                "d4 Nc6 e3 d5 f4 Nf6 Bd3 Bg4 Nf3 e6 O-O Bd6 c4",
            ),
        ],
    );
}

#[test]
fn the_other_replies_to_d4_have_their_lines() {
    assert_opening(
        RegisterGroup::White,
        "d4-other-replies",
        "Other Replies to 1. d4",
        "A40",
        &[
            (
                "Nimzo-Indian Defense",
                "d4 Nf6 c4 e6 Nc3 Bb4 e3 O-O Bd3 d5 Nf3 c5 O-O",
            ),
            (
                "Nimzo-Indian Defense, with c5",
                "d4 Nf6 c4 e6 Nc3 Bb4 e3 c5 Bd3 Nc6 Nf3 d6 O-O",
            ),
            (
                "Queen's Gambit Declined, with Nf6 First",
                "d4 Nf6 c4 e6 Nc3 d5 Bg5 Be7 e3 O-O Nf3",
            ),
            (
                "King's Indian Defense, with Nbd7",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 Nbd7 O-O e5 Qc2 c6 Rd1",
            ),
            (
                "King's Indian Defense, with e5",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 e5 O-O Nc6 d5 Ne7 b4",
            ),
            (
                "King's Indian Defense, with c5",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 c5 d5 e6 O-O exd5 cxd5",
            ),
            (
                "King's Indian Defense, with Nc6",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 Nc6 d5 Ne5 Nxe5 dxe5 Be3",
            ),
            (
                "King's Indian Defense, with Bg4",
                "d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 Bg4 O-O Nbd7 Be3",
            ),
            (
                "Grünfeld Defense",
                "d4 Nf6 c4 g6 Nc3 d5 cxd5 Nxd5 e4 Nxc3 bxc3 Bg7 Bc4 c5 Ne2 Nc6 Be3 O-O O-O",
            ),
            (
                "Old Indian Defense",
                "d4 Nf6 c4 d6 Nc3 Nbd7 e4 e5 Nf3 Be7 Be2 O-O O-O",
            ),
            (
                "Budapest Gambit, with Bc5",
                "d4 Nf6 c4 e5 dxe5 Ng4 Nf3 Bc5 e3 Nc6 Nc3 Ngxe5 Be2 O-O O-O",
            ),
            (
                "Budapest Gambit, with Nc6",
                "d4 Nf6 c4 e5 dxe5 Ng4 Nf3 Nc6 Nc3 Ngxe5 e3",
            ),
            (
                "Budapest Gambit, with d6",
                "d4 Nf6 c4 e5 dxe5 Ng4 Nf3 d6 Bg5 f6 exf6 Nxf6 Nc3",
            ),
            (
                "Benko Gambit",
                "d4 Nf6 c4 c5 d5 b5 cxb5 a6 bxa6 Bxa6 Nc3 d6 g3 g6 Bg2 Bg7 Nf3 O-O O-O",
            ),
            (
                "Queen's Gambit Declined, with e6 First",
                "d4 e6 c4 d5 Nc3 Nf6 Bg5 Be7 e3 O-O Nf3",
            ),
            (
                "With e6 and dxc4",
                "d4 e6 c4 d5 Nc3 dxc4 e4 Nf6 Bxc4 Bb4 e5 Nd5 Ne2",
            ),
            (
                "With e6 and b6",
                "d4 e6 c4 b6 Nc3 Bb7 e4 d6 Nf3 Nf6 Bd3 Be7 O-O",
            ),
            (
                "King's Indian Defense, with g6 First",
                "d4 g6 c4 Bg7 Nc3 d6 e4 Nf6 Nf3 O-O Be2 e5 O-O",
            ),
            (
                "Modern Defense, with Nc6",
                "d4 g6 c4 Bg7 Nc3 d6 e4 Nc6 Be3 e5 d5 Nce7 Bd3",
            ),
            (
                "Modern Defense, with e6",
                "d4 g6 c4 Bg7 Nc3 e6 e4 Ne7 Nf3 O-O Be2 d5 cxd5 exd5 e5",
            ),
            (
                "Modern Defense, with b6",
                "d4 g6 c4 Bg7 Nc3 b6 e4 Bb7 Nf3 d6 Bd3",
            ),
            (
                "Slav Defense, with c6 First",
                "d4 c6 c4 d5 Nf3 Nf6 Nc3 dxc4 a4 Bf5 e3 e6 Bxc4",
            ),
            (
                "King's Indian Defense, with d6 First",
                "d4 d6 c4 Nf6 Nc3 g6 e4 Bg7 Nf3 O-O Be2",
            ),
            ("With d6 and e6", "d4 d6 c4 e6 Nc3 Nf6 e4 Be7 Nf3 O-O Be2"),
            (
                "Benoni Defense, with e5 and f5",
                "d4 c5 d5 d6 c4 e5 Nc3 f5 e4 Nf6 exf5 Bxf5 Bd3",
            ),
            (
                "Benoni Defense, with g6",
                "d4 c5 d5 d6 c4 g6 Nc3 Bg7 e4 Nf6 Nf3 O-O Be2",
            ),
            (
                "Benoni Defense, with e6",
                "d4 c5 d5 e6 c4 exd5 cxd5 d6 e4 Nf6 Nc3 Be7 Nf3 O-O Be2",
            ),
            (
                "Benoni Defense, with e5",
                "d4 c5 d5 e5 e4 d6 Nf3 Nf6 Nc3 Be7 Nd2 O-O Be2",
            ),
            (
                "Dutch Defense, with Bb4",
                "d4 f5 c4 Nf6 Nc3 e6 e3 Bb4 Bd2 O-O Bd3 d6 Nge2 b6 O-O",
            ),
            (
                "Dutch Defense, with g6",
                "d4 f5 c4 Nf6 Nc3 g6 Nf3 Bg7 e3 O-O Be2 d6 O-O",
            ),
            (
                "English Defense, with Nf6",
                "d4 b6 c4 Bb7 Nc3 e6 e4 Bb4 Bd3 Nf6 Qc2 O-O e5 Bxg2 exf6 Bxh1 Bxh7+",
            ),
            (
                "English Defense, with f5",
                "d4 b6 c4 Bb7 Nc3 e6 e4 Bb4 Bd3 f5 Qe2 Nf6 f3",
            ),
            (
                "With b6 and g6",
                "d4 b6 c4 Bb7 Nc3 g6 e4 Bg7 Nf3 e6 Bd3 Ne7 O-O",
            ),
            ("With Nc6 and d5", "d4 Nc6 Nf3 d5 c4 e6 Nc3 Nf6 Bg5"),
            ("With Nc6 and e5", "d4 Nc6 Nf3 e5 d5 Nce7 Nxe5"),
            (
                "Nimzo-Indian Defense, with b6",
                "d4 Nf6 c4 e6 Nc3 Bb4 e3 b6 Bd3 Bb7 Nf3 O-O O-O",
            ),
            (
                "With e6, dxc4 and Nc6",
                "d4 e6 c4 d5 Nc3 dxc4 e4 Nc6 Nf3 Nf6 Bxc4",
            ),
            (
                "Slav Defense, with Bg4",
                "d4 c6 c4 d5 Nf3 Nf6 Nc3 Bg4 Ne5 Bh5 cxd5 cxd5 Qb3",
            ),
            ("With Nc6, e5 and e4", "d4 Nc6 Nf3 e5 d5 e4 Ng5 Ne5 Nxe4"),
            (
                "Slav Defense, with Bf5",
                "d4 c6 c4 d5 Nf3 Nf6 Nc3 Bf5 cxd5 cxd5 Qb3 b6 e4",
            ),
        ],
    );
}

#[test]
fn the_hippopotamus_defense_has_its_lines() {
    assert_opening(
        RegisterGroup::BlackVsE4,
        "hippopotamus-defense",
        "Hippopotamus Defense",
        "B06",
        &[
            (
                "With Bc4 and Qd2",
                "e4 g6 d4 Bg7 Nf3 d6 Bc4 e6 O-O Ne7 Nc3 h6 Be3 b6 Qd2 Bb7 d5 e5",
            ),
            (
                "With Nc3, Be3 and Qd2",
                "e4 g6 d4 Bg7 Nf3 d6 Nc3 e6 Be3 Ne7 Qd2 h6 Be2 b6 O-O Bb7 Rfe1 Nd7",
            ),
            (
                "With Bc4 and c3",
                "e4 g6 d4 Bg7 Nf3 d6 Bc4 e6 O-O Ne7 c3 h6 Re1 b6 Nbd2 Bb7 Bb3 Nd7",
            ),
            (
                "With c3 and Bd3",
                "e4 g6 d4 Bg7 Nf3 d6 c3 e6 Bd3 Ne7 O-O h6 Nbd2 b6 Re1 Bb7 Nf1 Nd7",
            ),
            (
                "With c4",
                "e4 g6 d4 Bg7 c4 d6 Nc3 e6 Nf3 Ne7 Be2 h6 O-O b6 Be3 Bb7 Qd2 Nd7",
            ),
            (
                "With e5 and Nf3",
                "e4 g6 d4 Bg7 e5 d6 Nf3 dxe5 dxe5 Qxd1+ Kxd1 Bg4 Be2 Nd7",
            ),
            (
                "With e5 and f4",
                "e4 g6 d4 Bg7 e5 d6 f4 dxe5 fxe5 c5 Nf3 cxd4 Nxd4 Bxe5",
            ),
            (
                "With e5 and exd6",
                "e4 g6 d4 Bg7 e5 d6 exd6 cxd6 Nf3 Nf6 Be2 O-O O-O Nc6",
            ),
            (
                "With Bc4 and Qf3",
                "e4 g6 Bc4 Bg7 Qf3 e6 Nc3 Ne7 d3 d6 Bg5 h6 Be3 Nbc6",
            ),
            (
                "With Bc4 and Ng5",
                "e4 g6 Nf3 Bg7 Bc4 d6 Ng5 e6 d3 h6 Nf3 Ne7 O-O b6",
            ),
            (
                "With Nc3, Bc4 and d3",
                "e4 g6 Nc3 Bg7 Bc4 d6 Nf3 e6 d3 Ne7 O-O h6 Be3 d5 exd5 exd5 Bb3 d4",
            ),
            (
                "With Be3 and Long Castling",
                "e4 g6 d4 Bg7 Be3 d6 Nc3 e6 Qd2 Ne7 O-O-O h5 h4 a6 f3 b5 Nh3 Nd7",
            ),
            (
                "With Nc3 and h4",
                "e4 g6 d4 Bg7 Nf3 d6 Nc3 e6 h4 h6 Be3 a6 Qd2 Nd7 O-O-O b5",
            ),
            (
                "With f4",
                "e4 g6 d4 Bg7 f4 d6 Nf3 e6 Bd3 Ne7 O-O O-O Nc3 b6 Be3 c5",
            ),
            (
                "With e5, f4 and c3",
                "e4 g6 d4 Bg7 e5 d6 f4 dxe5 fxe5 c5 c3 Nc6 Nf3 Bg4",
            ),
            (
                "With Bc4 and d3",
                "e4 g6 Nf3 Bg7 Bc4 d6 O-O e6 d3 Ne7 c3 h6 Re1 b6 h3 Bb7",
            ),
        ],
    );
}

#[test]
fn the_replies_to_g3_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "g3-replies",
        "Replies to 1. g3",
        "A00",
        &[
            ("With d3 and Nf3", "g3 d5 Bg2 e5 d3 Nf6 Nf3 Nc6 O-O Be7"),
            ("With b3", "g3 d5 Bg2 e5 b3 Nf6 Bb2 Bd6 e3 O-O Ne2 c6"),
            (
                "With an Early Nf3",
                "g3 d5 Bg2 e5 Nf3 e4 Nd4 c5 Nb3 c4 Nd4 Bc5 c3 Nc6",
            ),
            ("With d4", "g3 d5 Bg2 e5 d4 e4 c4 c6 Nc3 Nf6"),
            ("With c4", "g3 d5 Bg2 e5 c4 d4 d3 Nc6 Nf3 Nf6 O-O a5"),
            ("With c3", "g3 d5 Bg2 e5 c3 Nf6 d3 Nc6 Nf3 Be7"),
            (
                "With e3 and Ne2",
                "g3 d5 Bg2 e5 e3 Nf6 Ne2 Bd6 O-O O-O d4 e4",
            ),
        ],
    );
}

#[test]
fn the_replies_to_b3_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "b3-replies",
        "Replies to 1. b3",
        "A01",
        &[
            (
                "With Bb5 and f4",
                "b3 e5 Bb2 Nc6 e3 d5 Bb5 Bd6 f4 Qh4+ g3 Qe7 Nf3 f6",
            ),
            (
                "With Bb5 and Bxc6",
                "b3 e5 Bb2 Nc6 e3 d5 Bb5 Bd6 Bxc6+ bxc6 Nf3 f6 O-O Ne7",
            ),
            (
                "With g3",
                "b3 e5 Bb2 Nc6 g3 d5 Bg2 Nf6 e3 Bd6 Ne2 O-O O-O Re8",
            ),
            ("With e4", "b3 e5 Bb2 Nc6 e4 Nf6 Nc3 Bc5 Nf3 d6"),
            (
                "With Bb5 and Nf3",
                "b3 e5 Bb2 Nc6 e3 d5 Bb5 Bd6 Nf3 f6 O-O Ne7 d4 e4",
            ),
            (
                "With an Early Nf3",
                "b3 e5 Bb2 Nc6 Nf3 e4 Nd4 Nxd4 Bxd4 d5 e3 Bf5",
            ),
            ("With d3", "b3 e5 Bb2 Nc6 d3 d5 Nd2 Nf6 Ngf3 e4 dxe4 dxe4"),
        ],
    );
}

#[test]
fn the_replies_to_f4_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "f4-replies",
        "Replies to 1. f4",
        "A02",
        &[
            (
                "With d4 and Bd3",
                "f4 d5 Nf3 g6 e3 Bg7 d4 Nf6 Bd3 O-O O-O c5 c3 b6",
            ),
            (
                "With Be2 and d3",
                "f4 d5 Nf3 g6 e3 Bg7 Be2 Nf6 O-O O-O d3 c5 Qe1 Nc6",
            ),
            (
                "With g3",
                "f4 d5 Nf3 g6 g3 Bg7 Bg2 Nf6 O-O O-O d3 c5 c3 Nc6",
            ),
            (
                "With an Early d4 and c4",
                "f4 d5 d4 g6 e3 Bg7 Nf3 Nf6 c4 c5 cxd5 O-O",
            ),
        ],
    );
}

#[test]
fn the_replies_to_b4_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "b4-replies",
        "Replies to 1. b4",
        "A00",
        &[
            (
                "With Nf3 and e3",
                "b4 e5 Bb2 Bxb4 Bxe5 Nf6 Nf3 O-O e3 d5 Be2 c5 O-O Nc6",
            ),
            (
                "With e3 and c4",
                "b4 e5 Bb2 Bxb4 Bxe5 Nf6 e3 O-O Nf3 d5 c4 Nc6",
            ),
            ("With a3", "b4 e5 Bb2 Bxb4 Bxe5 Nf6 a3 Be7 e3 O-O Nf3 d5"),
            ("With c3", "b4 e5 Bb2 Bxb4 Bxe5 Nf6 c3 Be7 e3 O-O Nf3 d5"),
            (
                "With an Early c4",
                "b4 e5 Bb2 Bxb4 Bxe5 Nf6 c4 O-O e3 Nc6 Bb2 d5",
            ),
            ("With b5", "b4 e5 b5 d5 Bb2 Bd6 e3 Nf6 Nf3 Qe7"),
            ("With an Early a3", "b4 e5 a3 d5 Bb2 Bd6 e3 Nf6 Nf3 Qe7"),
        ],
    );
}

#[test]
fn the_replies_to_nc3_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "nc3-replies",
        "Replies to 1. Nc3",
        "A00",
        &[
            (
                "With e4 and Nce2",
                "Nc3 d5 e4 d4 Nce2 e5 Ng3 Be6 Nf3 f6 Bb5+ c6 Ba4 Na6",
            ),
            (
                "With d4 and Bg5",
                "Nc3 d5 d4 Nf6 Bg5 e6 e3 Be7 Nf3 O-O Bd3 c5",
            ),
            ("With e3 and d4", "Nc3 d5 e3 e5 d4 e4 f3 Nf6 fxe4 dxe4"),
            (
                "With e4 and Nb5",
                "Nc3 d5 e4 d4 Nb5 e5 Nf3 c6 Na3 Bxa3 bxa3 Nf6",
            ),
            ("With e3 and Qh5", "Nc3 d5 e3 e5 Qh5 Nc6 Bb5 Qd6"),
            (
                "With d4 and Bf4",
                "Nc3 d5 d4 Nf6 Bf4 e6 e3 Bb4 Bd3 c5 Nf3 c4 Be2 Ne4",
            ),
            (
                "With d4, Nf3 and Bg5",
                "Nc3 d5 d4 Nf6 Nf3 e6 Bg5 Be7 e3 O-O Bd3 c5",
            ),
            ("With e4 and Nd5", "Nc3 d5 e4 d4 Nd5 c6 Nf4 e5 Nd3 Bd6"),
        ],
    );
}

#[test]
fn the_replies_to_g4_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "g4-replies",
        "Replies to 1. g4",
        "A00",
        &[
            (
                "With c4 and Qxb7",
                "g4 d5 Bg2 Bxg4 c4 c6 cxd5 cxd5 Qb3 Nf6 Qxb7 Nbd7",
            ),
            ("With c4 and Qb3", "g4 d5 Bg2 Bxg4 c4 c6 Qb3 e6 Qxb7 Nd7"),
            ("With e3", "g4 d5 e3 e5 Bg2 Nc6 h3 Be6 d3 Qd7"),
            ("With g5", "g4 d5 g5 e5 d4 exd4 Qxd4 Nc6 Qa4 Bd6"),
            ("With h3", "g4 d5 h3 e5 Bg2 Nc6 d4 exd4"),
            ("With c3", "g4 d5 Bg2 Bxg4 c3 e5 d4 exd4 cxd4 Nc6"),
            (
                "With c4 and Bxd5",
                "g4 d5 Bg2 Bxg4 c4 c6 cxd5 cxd5 Qb3 Nf6 Bxd5 Qxd5 Qxd5 Nxd5",
            ),
        ],
    );
}

#[test]
fn the_replies_to_d3_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "d3-replies",
        "Replies to 1. d3",
        "A00",
        &[
            ("With Nf3 and g3", "d3 d5 Nf3 Nf6 g3 Nc6 Bg2 e5 O-O Be7"),
            ("With e4", "d3 d5 e4 dxe4 dxe4 Qxd1+ Kxd1 Nf6 f3 e5 Be3 Be6"),
            ("With e3", "d3 d5 e3 e5 Be2 Nf6 Nf3 Bd6 O-O O-O"),
            ("With g3", "d3 d5 g3 e5 Bg2 Nf6 Nf3 Nc6 O-O Be7"),
            ("With Nc3", "d3 d5 Nc3 e5 e4 d4 Nce2 c5"),
            ("With c3", "d3 d5 c3 e5 Nd2 Nf6 Ngf3 Nc6"),
        ],
    );
}

#[test]
fn the_replies_to_nh3_have_their_lines() {
    assert_opening(
        RegisterGroup::BlackVsOther,
        "nh3-replies",
        "Replies to 1. Nh3",
        "A00",
        &[
            ("With g3", "Nh3 d5 g3 e5 Bg2 Nc6 O-O h5 d3 h4"),
            (
                "With f4, and a Quick Checkmate",
                "Nh3 d5 f4 Bxh3 gxh3 e5 fxe5 Qh4#",
            ),
            ("With d4", "Nh3 d5 d4 Nf6 Nf4 c5 e3 Nc6"),
            ("With e3", "Nh3 d5 e3 e5 d4 Nc6"),
        ],
    );
}

/// The clear errors by the opponent that Stockfish 19 found when the Openings
/// were added. Extend the list when a new Line relies on one.
/// Gambits and early queen moves get a description of what is wrong instead of
/// the word "mistake".
#[test]
fn lines_that_rely_on_an_opponents_error_say_so() {
    for (id, line_id, error, wording) in [
        ("italian-game", "italian-fried-liver", "Nxd5", "mistake"),
        ("e4-other-replies", "e4-scandinavian-qe6", "Nc6", "mistake"),
        ("e4-other-replies", "e4-scandinavian-qe6", "Nf6", "mistake"),
        (
            "queens-gambit",
            "queens-gambit-accepted-b5",
            "b5",
            "mistake",
        ),
        (
            "queens-gambit",
            "queens-gambit-accepted-b5",
            "cxb5",
            "mistake",
        ),
        (
            "kings-pawn-game",
            "kings-pawn-scholars-mate",
            "Qh5",
            "too early",
        ),
        ("kings-pawn-game", "kings-pawn-kings-gambit", "f4", "risky"),
        ("scandinavian-defense", "scandinavian-e5", "e5", "mistake"),
        ("slav-defense", "slav-c5", "c5", "mistake"),
        ("scotch-game", "scotch-trade-nf6", "Nf6", "mistake"),
        ("scotch-game", "scotch-trade-nf6", "Nh5", "mistake"),
        ("scotch-game", "scotch-classical-nf6", "Nf6", "mistake"),
        ("scotch-game", "scotch-d6", "Nxd8", "mistake"),
        ("scotch-game", "scotch-nf6", "Nf6", "mistake"),
        ("sicilian-defense", "sicilian-nc6-ng5", "Ng5", "mistake"),
        ("french-defense", "french-advance-bb5", "O-O", "mistake"),
        ("scotch-game", "scotch-nf6", "Bc5", "mistake"),
        ("nf3-replies", "nf3-tennison", "e4", "risky"),
        ("nf3-replies", "nf3-e4-ne5", "O-O", "mistake"),
        ("e3-replies", "e3-qh5-bc4", "Qh5", "too early"),
        ("e3-replies", "e3-qh5-bc4", "Nf3", "mistake"),
        ("e3-replies", "e3-qh5-qf3", "Ne2", "mistake"),
        ("e3-replies", "e3-nf3", "Bxd3", "mistake"),
        ("e3-replies", "e3-bc4", "Nf3", "mistake"),
        ("englund-gambit", "englund-qe7-bb4", "e5", "risky"),
        ("englund-gambit", "englund-qe7-nb4", "Nb4", "mistake"),
        ("englund-gambit", "englund-qe7-nb4", "c5", "mistake"),
        ("englund-gambit", "englund-f6-fxe5", "fxe5", "mistake"),
        ("englund-gambit", "englund-f6-fxe5", "Qxe4+", "mistake"),
        ("philidor-defense", "philidor-bg4-qe7", "Bxf3", "mistake"),
        ("philidor-defense", "philidor-bg4-qe7", "Nf6", "mistake"),
        ("philidor-defense", "philidor-bg4-qd7", "Qd7", "mistake"),
        ("philidor-defense", "philidor-bg4-qd7", "Qc6", "mistake"),
        ("philidor-defense", "philidor-bg4-qf6", "b6", "mistake"),
        ("philidor-defense", "philidor-nc6-nd4", "Nd4", "mistake"),
        ("philidor-defense", "philidor-f6", "f6", "mistake"),
        ("philidor-defense", "philidor-f6", "Ne7", "mistake"),
        ("philidor-defense", "philidor-f6", "fxe5", "mistake"),
        ("philidor-defense", "philidor-nd7-be7", "Be7", "mistake"),
        ("philidor-defense", "philidor-nd7-h6", "h6", "mistake"),
        ("philidor-defense", "philidor-nd7-h6", "Nxe5", "mistake"),
        ("petrovs-defense", "petrov-nxe4-nf6", "Nxe4", "risky"),
        ("petrovs-defense", "petrov-nxe4-d5", "d5", "mistake"),
        ("petrovs-defense", "petrov-stafford-h5", "Nc6", "mistake"),
        ("petrovs-defense", "petrov-stafford-h5", "h5", "mistake"),
        ("petrovs-defense", "petrov-qe7-nxe4-bg4", "Bg4", "mistake"),
        ("petrovs-defense", "petrov-qe7-nxe4-bg4", "Nc6", "mistake"),
        ("petrovs-defense", "petrov-qe7-qxe4-bg4", "Bg4", "mistake"),
        ("petrovs-defense", "petrov-bc5", "Bc5", "mistake"),
        ("petrovs-defense", "petrov-bc5", "d6", "mistake"),
        ("vienna-game", "vienna-gambit-ng8", "exf4", "mistake"),
        ("vienna-game", "vienna-gambit-qe7", "Qe7", "mistake"),
        ("vienna-game", "vienna-gambit-qe7", "d6", "mistake"),
        ("vienna-game", "vienna-gambit-qe7", "Qd8", "mistake"),
        ("vienna-game", "vienna-gambit-nc6", "Nc6", "mistake"),
        ("vienna-game", "vienna-gambit-d6-nc6", "a6", "mistake"),
        ("vienna-game", "vienna-gambit-d5-nxc3", "Nc6", "mistake"),
        ("vienna-game", "vienna-gambit-d5-nxc3", "O-O", "mistake"),
        ("bishops-opening", "bishops-nc6-ng5", "d6", "mistake"),
        ("bishops-opening", "bishops-bc5-nf6-oo", "Nf6", "mistake"),
        ("bishops-opening", "bishops-bc5-nf6-nxe4", "Nxe4", "mistake"),
        ("bishops-opening", "bishops-bc5-nf6-nxe4", "Bb6", "mistake"),
        ("bishops-opening", "bishops-d6-bg4", "Nc6", "mistake"),
        ("bishops-opening", "bishops-qf6", "Qf6", "mistake"),
        ("bishops-opening", "bishops-qf6", "c6", "mistake"),
        ("bishops-opening", "bishops-qf6", "exd4", "mistake"),
        ("bishops-opening", "bishops-qh4", "Qh4", "mistake"),
        ("kings-gambit", "kings-gambit-nc6-d5", "f4", "risky"),
        ("kings-gambit", "kings-gambit-nc6-d6", "d6", "mistake"),
        ("kings-gambit", "kings-gambit-g5-h5", "h5", "mistake"),
        ("kings-gambit", "kings-gambit-g5-bxg4", "Bxg4", "mistake"),
        ("kings-gambit", "kings-gambit-g5-f6", "f6", "mistake"),
        ("kings-gambit", "kings-gambit-g5-f6", "fxg5", "mistake"),
        ("kings-gambit", "kings-gambit-d6-nf6", "Nf6", "mistake"),
        ("kings-gambit", "kings-gambit-d6-bg4", "Bg4", "mistake"),
        ("kings-gambit", "kings-gambit-d6-bg4", "Bxf3", "mistake"),
        ("kings-gambit", "kings-gambit-nf6", "Nd5", "mistake"),
        ("kings-gambit", "kings-gambit-nf6", "Bxd6", "mistake"),
        ("kings-gambit", "kings-gambit-bc5", "Bc5", "mistake"),
        (
            "kings-gambit",
            "kings-gambit-declined-bc5",
            "Bb4+",
            "mistake",
        ),
        ("kings-gambit", "kings-gambit-declined-d6", "Bg4", "mistake"),
        (
            "kings-gambit",
            "kings-gambit-falkbeer-qxd5",
            "Qxd5",
            "mistake",
        ),
        ("english-opening", "english-e5-nc6-bc5", "Be6", "mistake"),
        ("english-opening", "english-e5-nc6-nd4", "Nd4", "mistake"),
        ("english-opening", "english-e5-nc6-nd4", "Nb5", "mistake"),
        ("english-opening", "english-e5-nc6-ne7", "d6", "mistake"),
        ("english-opening", "english-e5-nc6-ne7", "Bd7", "mistake"),
        ("english-opening", "english-nf6-e6-bb4", "Bb4", "mistake"),
        ("english-opening", "english-nf6-e6-bb4", "Bxc3", "mistake"),
        ("english-opening", "english-d5-qd8-bg4", "Bg4", "mistake"),
        ("pirc-defense", "pirc-nc3-nf3-be3", "O-O", "mistake"),
        ("pirc-defense", "pirc-nc3-e5", "e5", "mistake"),
        ("pirc-defense", "pirc-e5", "e5", "mistake"),
        ("pirc-defense", "pirc-e5", "Nh3", "mistake"),
        ("pirc-defense", "pirc-e5", "Bf4", "mistake"),
        ("pirc-defense", "pirc-nf3-d4-be3", "O-O", "mistake"),
        ("pirc-defense", "pirc-nf3-d4-e5", "e5", "mistake"),
        ("pirc-defense", "pirc-nf3-ng5", "Nxf7", "mistake"),
        ("pirc-defense", "pirc-nf3-bc4", "Bc4", "mistake"),
        ("pirc-defense", "pirc-nf3-bc4", "Ng5", "mistake"),
        ("pirc-defense", "pirc-nf3-d4-nxe4", "d4", "mistake"),
        ("pirc-defense", "pirc-qf3", "Qf3", "too early"),
        ("pirc-defense", "pirc-qh5", "Qh5", "too early"),
        ("modern-defense", "modern-d4-nf3-nc3-bd3", "O-O", "mistake"),
        ("modern-defense", "modern-d4-nf3-nc3-e5", "e5", "mistake"),
        (
            "modern-defense",
            "modern-d4-nf3-bc4-castles",
            "O-O",
            "mistake",
        ),
        ("modern-defense", "modern-d4-e5-f4", "e5", "mistake"),
        ("modern-defense", "modern-d4-e5-dxe5", "dxe5", "mistake"),
        ("modern-defense", "modern-nf3-bc4-ng5", "Qf3", "mistake"),
        ("modern-defense", "modern-bc4-qf3", "Qf3", "too early"),
        ("modern-defense", "modern-bc4-qf3", "Nge2", "mistake"),
        ("modern-defense", "modern-qf3", "Qf3", "too early"),
        ("modern-defense", "modern-qf3", "Nge2", "mistake"),
        ("modern-defense", "modern-e5", "e5", "mistake"),
        (
            "kings-indian-defense",
            "kings-indian-four-pawns-e5",
            "e5",
            "mistake",
        ),
        ("kings-indian-defense", "kings-indian-nc3-e4", "e4", "risky"),
        ("pirc-defense", "pirc-nf3-d4-e5", "dxe5", "mistake"),
        ("modern-defense", "modern-d4-nf3-nc3-e5", "dxe5", "mistake"),
        ("modern-defense", "modern-d4-e5-f4", "f4", "mistake"),
        ("modern-defense", "modern-f4", "f4", "mistake"),
        ("kings-indian-defense", "kings-indian-f3", "f3", "mistake"),
        ("kings-indian-defense", "kings-indian-e4", "e4", "mistake"),
        ("london-system", "london-nc6-e6", "Nxe5", "mistake"),
        ("london-system", "london-nf6-d6", "e5", "mistake"),
        ("london-system", "london-nc6-f6", "e5", "mistake"),
        ("london-system", "london-nc6-bb5", "Bd6", "mistake"),
        ("london-system", "london-nc6-bb5", "bxc6", "mistake"),
        ("london-system", "london-f6", "e5", "mistake"),
        ("london-system", "london-f6", "fxe5", "mistake"),
        ("london-system", "london-f6", "g6", "mistake"),
        ("ruy-lopez", "ruy-lopez-classical-d6", "d6", "mistake"),
        ("ruy-lopez", "ruy-lopez-classical-d6", "Bb4+", "mistake"),
        ("ruy-lopez", "ruy-lopez-classical-d6", "Bd7", "mistake"),
        ("ruy-lopez", "ruy-lopez-classical-d6", "Bc5", "mistake"),
        ("ruy-lopez", "ruy-lopez-morphy-nxe4", "Be6", "mistake"),
        ("ruy-lopez", "ruy-lopez-morphy-early-bc5", "Nf6", "mistake"),
        ("ruy-lopez", "ruy-lopez-morphy-early-bc5", "Bb4+", "mistake"),
        ("ruy-lopez", "ruy-lopez-steinitz-a6", "a6", "mistake"),
        ("ruy-lopez", "ruy-lopez-berlin-bc5", "Bxd4", "mistake"),
        ("ruy-lopez", "ruy-lopez-berlin-a6", "a6", "mistake"),
        ("ruy-lopez", "ruy-lopez-berlin-a6", "O-O", "mistake"),
        ("ruy-lopez", "ruy-lopez-berlin-nf6-nxe5", "Nxe5", "mistake"),
        ("ruy-lopez", "ruy-lopez-berlin-nf6-nxe5", "Be7", "mistake"),
        ("ruy-lopez", "ruy-lopez-berlin-nf6-nxe5", "O-O", "mistake"),
        ("ruy-lopez", "ruy-lopez-berlin-nxe4-d5", "d5", "mistake"),
        ("ruy-lopez", "ruy-lopez-berlin-nxe4-d5", "Nf6", "mistake"),
        ("ruy-lopez", "ruy-lopez-berlin-nxe4-d5", "Bd7", "mistake"),
        ("ruy-lopez", "ruy-lopez-qf6", "Bc5", "mistake"),
        ("ruy-lopez", "ruy-lopez-f6", "f6", "mistake"),
        ("ruy-lopez", "ruy-lopez-bd6", "Nf6", "mistake"),
        ("ruy-lopez", "ruy-lopez-schliemann", "bxc6", "mistake"),
        ("caro-kann-defense", "caro-kann-bc4-bb3", "Bc4", "mistake"),
        ("caro-kann-defense", "caro-kann-nd2", "Nxf7", "mistake"),
        ("caro-kann-defense", "caro-kann-nd2", "Qh5+", "mistake"),
        ("caro-kann-defense", "caro-kann-nd2", "Nxg6", "mistake"),
        (
            "kings-pawn-game",
            "kings-pawn-italian-d3-ng5",
            "Ng5",
            "mistake",
        ),
        (
            "kings-pawn-game",
            "kings-pawn-italian-d3-ng5",
            "Nxf7",
            "mistake",
        ),
        (
            "kings-pawn-game",
            "kings-pawn-italian-ng5",
            "Ng5",
            "mistake",
        ),
        (
            "kings-pawn-game",
            "kings-pawn-scotch-nxc6-be3",
            "Be3",
            "mistake",
        ),
        ("kings-pawn-game", "kings-pawn-scotch-ng5", "Ng5", "mistake"),
        (
            "kings-pawn-game",
            "kings-pawn-scotch-ng5",
            "Nxf7",
            "mistake",
        ),
        (
            "kings-pawn-game",
            "kings-pawn-four-knights-bc4",
            "Bxd5",
            "mistake",
        ),
        (
            "kings-pawn-game",
            "kings-pawn-bishop-qh5",
            "Qh5",
            "too early",
        ),
        ("kings-pawn-game", "kings-pawn-bishop-qh5", "d3", "mistake"),
        (
            "kings-pawn-game",
            "kings-pawn-center-qd1",
            "Nxd5",
            "mistake",
        ),
        (
            "kings-pawn-game",
            "kings-pawn-kings-gambit-e5",
            "e5",
            "mistake",
        ),
        ("kings-pawn-game", "kings-pawn-qf3", "Qf3", "too early"),
        (
            "queens-pawn-game",
            "queens-pawn-london-nc3",
            "Bd3",
            "mistake",
        ),
        (
            "queens-pawn-game",
            "queens-pawn-london-nc3",
            "bxc3",
            "mistake",
        ),
        ("queens-pawn-game", "queens-pawn-nc3-bf4", "Nf3", "mistake"),
        (
            "queens-pawn-game",
            "queens-pawn-nc3-bf4-a3",
            "Nf3",
            "mistake",
        ),
        (
            "queens-pawn-game",
            "queens-pawn-nc3-bf4-a3",
            "Qd2",
            "mistake",
        ),
        (
            "queens-pawn-game",
            "queens-pawn-blackmar-diemer",
            "e4",
            "risky",
        ),
        ("queens-pawn-game", "queens-pawn-e4-f3", "f3", "mistake"),
        (
            "scandinavian-defense",
            "scandinavian-b4-nb5",
            "Nb5",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-nf3-castles-c3",
            "c3",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-d4-nc3",
            "Nc3",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-c4-qe2",
            "c4",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-c4-be2",
            "Be2",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-tennison-qe2",
            "Nf3",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-tennison-qe2",
            "Qe2",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-tennison-qe2",
            "Ngxe4",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-tennison-bc4",
            "Bc4",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-tennison-bc4",
            "Nc3",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-tennison-d3",
            "Qxd3",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-nf3-ne5-castles",
            "O-O",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-nc3-d3-f4",
            "Nc3",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-nc3-nd5-nf3",
            "Nd5",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-nc3-nd5-nf3",
            "Nf3",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-nc3-nb5",
            "Nb5",
            "mistake",
        ),
        (
            "scandinavian-defense",
            "scandinavian-d4-gambit-bd3",
            "d4",
            "risky",
        ),
        (
            "scandinavian-defense",
            "scandinavian-f3-bc4",
            "f3",
            "mistake",
        ),
        (
            "queens-gambit",
            "queens-gambit-accepted-nc6",
            "Bg4",
            "mistake",
        ),
        (
            "queens-gambit",
            "queens-gambit-accepted-b5-bd7",
            "Bd7",
            "mistake",
        ),
        (
            "queens-gambit",
            "queens-gambit-accepted-b5-bd7",
            "cxb3",
            "mistake",
        ),
        ("queens-gambit", "queens-gambit-marshall", "O-O", "mistake"),
        ("queens-gambit", "queens-gambit-marshall", "Nd5", "mistake"),
        (
            "queens-gambit",
            "queens-gambit-marshall-nc6",
            "Bg4",
            "mistake",
        ),
        (
            "queens-gambit",
            "queens-gambit-marshall-nc6",
            "Ne5",
            "mistake",
        ),
        (
            "queens-gambit",
            "queens-gambit-marshall-qxd5-qd8",
            "Bh5",
            "mistake",
        ),
        (
            "queens-gambit",
            "queens-gambit-marshall-qxd5-qa5",
            "Qxb2",
            "mistake",
        ),
        (
            "queens-gambit",
            "queens-gambit-chigorin-nf6",
            "Bg4",
            "mistake",
        ),
        ("queens-gambit", "queens-gambit-baltic", "Qxd5", "mistake"),
        (
            "queens-gambit",
            "queens-gambit-declined-dxc4",
            "Bxc3+",
            "mistake",
        ),
        (
            "queens-gambit",
            "queens-gambit-declined-dxc4",
            "Nf6",
            "mistake",
        ),
        ("queens-gambit", "queens-gambit-slav-bf5", "Bf5", "mistake"),
        ("queens-gambit", "queens-gambit-slav-bf5", "Qd7", "mistake"),
        ("queens-gambit", "queens-gambit-slav-bg4", "Bg4", "mistake"),
        ("queens-gambit", "queens-gambit-slav-bg4", "Bh5", "mistake"),
        (
            "queens-gambit",
            "queens-gambit-slav-nf6-bg4",
            "Bf5",
            "mistake",
        ),
        ("italian-game", "italian-giuoco-d5", "d5", "too early"),
        ("italian-game", "italian-ng5-bc5", "Bc5", "risky"),
        ("italian-game", "italian-ng5-nxe4", "Nxe4", "mistake"),
        ("italian-game", "italian-ng5-qe7", "Qe7", "mistake"),
        ("italian-game", "italian-ng5-qe7", "h6", "mistake"),
        ("italian-game", "italian-h6-exd4", "Nf6", "mistake"),
        ("italian-game", "italian-h6-exd4", "Kxf7", "mistake"),
        ("italian-game", "italian-h6-d6", "dxe5", "mistake"),
        ("italian-game", "italian-d6-bg4", "Bg4", "mistake"),
        ("italian-game", "italian-nd4", "Nd4", "mistake"),
        ("italian-game", "italian-nd4", "Nf6", "mistake"),
        ("italian-game", "italian-f5", "f5", "risky"),
        ("italian-game", "italian-philidor-bg4", "Nf6", "mistake"),
        ("italian-game", "italian-petrov-nxe4-nf6", "Nxe4", "risky"),
        ("italian-game", "italian-petrov-nxe4-nf6", "Nf6", "mistake"),
        ("italian-game", "italian-petrov-nxe4-d5", "d5", "mistake"),
        ("italian-game", "italian-petrov-nc6", "Nc6", "mistake"),
        ("italian-game", "italian-petrov-nc6", "h5", "mistake"),
        ("italian-game", "italian-bc5-qh4", "Bc5", "mistake"),
        ("italian-game", "italian-bc5-qh4", "Qh4", "mistake"),
        ("italian-game", "italian-elephant-qxd5", "e4", "mistake"),
        ("italian-game", "italian-elephant-qxd5", "exf3", "mistake"),
        ("italian-game", "italian-greco-c6", "Qf6", "mistake"),
        ("italian-game", "italian-greco-c6", "Qg6", "mistake"),
        ("italian-game", "italian-greco-bc5", "Bc5", "mistake"),
        ("italian-game", "italian-greco-bc5", "Qd6", "mistake"),
        ("italian-game", "italian-greco-bc5", "exd4", "mistake"),
        ("italian-game", "italian-damiano", "f6", "mistake"),
        ("italian-game", "italian-damiano", "fxe5", "mistake"),
        ("e4-other-replies", "e4-modern-nd7", "Ngf6", "mistake"),
        ("e4-other-replies", "e4-modern-nd7", "dxe5", "mistake"),
        ("e4-other-replies", "e4-alekhine-ne4", "Ne4", "risky"),
        ("e4-other-replies", "e4-alekhine-ne4", "Ne4", "mistake"),
        ("e4-other-replies", "e4-alekhine-ne4", "Ng5", "mistake"),
        ("slav-defense", "slav-nc3-bf4-e4", "e5", "mistake"),
        ("slav-defense", "slav-nc3-bf4-e4", "Nxd5", "mistake"),
        ("slav-defense", "slav-bg5-bxf6", "Bxf6", "mistake"),
        ("slav-defense", "slav-e4", "e4", "risky"),
        ("scotch-game", "scotch-trade-c5", "c5", "mistake"),
        ("scotch-game", "scotch-trade-b6", "b6", "mistake"),
        ("scotch-game", "scotch-trade-b6-bc5", "Bc5", "mistake"),
        ("scotch-game", "scotch-trade-qe7", "Qe7", "mistake"),
        ("scotch-game", "scotch-trade-nf6-qe7", "Qe7", "mistake"),
        ("scotch-game", "scotch-ne5-bc5", "Ne5", "mistake"),
        ("scotch-game", "scotch-ne5-bc5", "Bxd4", "mistake"),
        ("scotch-game", "scotch-ne5-bc5", "Nc6", "mistake"),
        ("scotch-game", "scotch-nge7", "Nge7", "mistake"),
        ("scotch-game", "scotch-nge7", "g6", "mistake"),
        ("scotch-game", "scotch-classical-nxd4", "Nf6", "mistake"),
        ("scotch-game", "scotch-classical-nxd4", "Ng8", "mistake"),
        ("scotch-game", "scotch-classical-d6", "d6", "mistake"),
        ("scotch-game", "scotch-four-knights-bc5", "O-O", "mistake"),
        ("scotch-game", "scotch-d6-kxd8", "Nf6", "mistake"),
        ("scotch-game", "scotch-f6", "f6", "mistake"),
        ("scotch-game", "scotch-f6-nxe5", "Nxe5", "mistake"),
        ("scotch-game", "scotch-d5", "d5", "mistake"),
        ("scotch-game", "scotch-d5-d4", "d4", "mistake"),
        ("scotch-game", "scotch-d5-d4", "dxc3", "mistake"),
        ("scotch-game", "scotch-bd6", "Bd6", "mistake"),
        ("scotch-game", "scotch-nf6-ng4", "Bc5", "mistake"),
        ("scotch-game", "scotch-early-bb4", "Bb4+", "mistake"),
        ("scotch-game", "scotch-early-bb4", "Ba5", "mistake"),
        ("scotch-game", "scotch-early-qf6", "Qf6", "mistake"),
        ("alapin-variation", "alapin-nc6-d5-qd8", "Qd8", "mistake"),
        ("alapin-variation", "alapin-nc6-d5-qd8", "Ne5", "mistake"),
        ("alapin-variation", "alapin-nc6-d5-qa5", "Qa5", "mistake"),
        ("alapin-variation", "alapin-nc6-d5-e6", "Bxc3", "mistake"),
        ("alapin-variation", "alapin-nc6-d5-nf6", "Nf6", "mistake"),
        ("alapin-variation", "alapin-nc6-d5-nf6", "Nb4", "mistake"),
        ("alapin-variation", "alapin-nc6-e6-nce7", "Nce7", "mistake"),
        ("alapin-variation", "alapin-nc6-d6", "d6", "mistake"),
        ("alapin-variation", "alapin-nc6-d6", "Ngf6", "mistake"),
        ("alapin-variation", "alapin-nc6-d6", "g6", "mistake"),
        ("alapin-variation", "alapin-nc6-g6", "g6", "mistake"),
        ("alapin-variation", "alapin-nc6-g6", "Ne5", "mistake"),
        ("alapin-variation", "alapin-nc6-e5-nce7", "Nce7", "mistake"),
        ("alapin-variation", "alapin-nc6-nf6", "Nf6", "mistake"),
        ("alapin-variation", "alapin-nc6-nf6", "Ng6", "mistake"),
        ("alapin-variation", "alapin-e6-cxd4-bb4", "Nbc6", "mistake"),
        ("alapin-variation", "alapin-d6-nf6-nc6", "Ne5", "mistake"),
        ("alapin-variation", "alapin-g6-nc6", "Nc6", "mistake"),
        ("alapin-variation", "alapin-g6-nc6", "Ne5", "mistake"),
        ("nimzo-indian-defense", "nimzo-bd2-e4", "e4", "mistake"),
        ("nimzo-indian-defense", "nimzo-e4-qg4", "e4", "mistake"),
        ("nimzo-indian-defense", "nimzo-e4-qg4", "bxc3", "mistake"),
        ("nimzo-indian-defense", "nimzo-e4-bd2", "Bd2", "mistake"),
        ("nimzo-indian-defense", "nimzo-f3-bg5", "Bg5", "mistake"),
        ("nimzo-indian-defense", "nimzo-nc3-e4-f3", "e4", "risky"),
        ("nimzo-indian-defense", "nimzo-early-f3", "e4", "risky"),
        ("nimzo-indian-defense", "nimzo-early-e4", "e4", "mistake"),
        ("dutch-defense", "dutch-e4-qh5-qe5", "Qh5+", "too early"),
        ("dutch-defense", "dutch-e4-qh5-qe5", "Qe5", "mistake"),
        ("dutch-defense", "dutch-e4-qh5-qe5", "Nc3", "mistake"),
        ("dutch-defense", "dutch-e4-qh5-qe5", "Qf4", "mistake"),
        ("dutch-defense", "dutch-e4-qh5-qd5", "Qd5", "mistake"),
        ("dutch-defense", "dutch-e4-qh5-qd5", "Qf4", "mistake"),
        ("vienna-game", "vienna-f4-nc6-bg4", "d6", "mistake"),
        ("vienna-game", "vienna-f4-nc6-bg4", "Bg4", "mistake"),
        ("vienna-game", "vienna-f4-nc6-bxf3", "Bxf3", "mistake"),
        ("vienna-game", "vienna-f4-nc6-bxf3", "Nf6", "mistake"),
        ("vienna-game", "vienna-f4-nc6-nf6-bb4", "O-O", "mistake"),
        ("vienna-game", "vienna-f4-nc6-nf6-bb4", "Bxc3", "mistake"),
        ("vienna-game", "vienna-f4-nc6-nf6-bb4", "d6", "mistake"),
        ("vienna-game", "vienna-f4-nc6-exf4-bc5", "Bc5", "mistake"),
        ("vienna-game", "vienna-f4-nc6-exf4-bc5", "Bb6", "mistake"),
        ("vienna-game", "vienna-f4-nc6-exf4-bb4", "Bb4", "mistake"),
        ("vienna-game", "vienna-f4-nc6-nf6-ng6", "Nf6", "mistake"),
        ("vienna-game", "vienna-bc5-nc6", "Bxd4", "mistake"),
        ("vienna-game", "vienna-bc5-nf6", "Nf6", "mistake"),
        ("french-defense", "french-nf3-nc3-e5", "Bb5", "mistake"),
        ("french-defense", "french-nf3-nc3-d4", "d4", "mistake"),
        ("french-defense", "french-nf3-d3-bg5", "Bg5", "mistake"),
        ("french-defense", "french-nf3-d4", "d4", "mistake"),
        ("french-defense", "french-nf3-d4-ng5", "Ng5", "mistake"),
        ("french-defense", "french-nf3-e5-c3-bb5", "O-O", "mistake"),
        ("french-defense", "french-nf3-e5-nc3", "Nxd4", "mistake"),
        ("french-defense", "french-nf3-ne5", "Ne5", "mistake"),
        ("french-defense", "french-nf3-ne5", "Bb5+", "mistake"),
        ("french-defense", "french-nf3-ne5", "Bc4", "mistake"),
        ("french-defense", "french-nf3-ne5-qh5", "Qh5", "mistake"),
        ("french-defense", "french-nf3-ne5-qh5", "Nxg6", "mistake"),
        ("french-defense", "french-nf3-bb5", "Ba4", "mistake"),
        ("french-defense", "french-nf3-bb5", "Ne5", "mistake"),
        ("french-defense", "french-qf3", "Qf3", "too early"),
        ("french-defense", "french-qf3-c4", "c4", "mistake"),
        ("french-defense", "french-qf3-e5", "e5", "mistake"),
        ("french-defense", "french-qf3-e5", "d4", "mistake"),
        ("french-defense", "french-qh5", "Qh5", "too early"),
        ("french-defense", "french-qh5", "Qe5", "mistake"),
        ("french-defense", "french-f4", "O-O", "mistake"),
        ("french-defense", "french-nc3-e5", "e5", "mistake"),
        ("french-defense", "french-advance-c3-bb5", "Nf3", "mistake"),
        ("french-defense", "french-advance-nc3", "Nc3", "mistake"),
        ("french-defense", "french-advance-nc3", "Nxd4", "mistake"),
        ("french-defense", "french-advance-be3", "Be3", "mistake"),
        ("french-defense", "french-f3-d4", "f3", "mistake"),
        ("french-defense", "french-f3-d4", "fxe4", "mistake"),
        ("french-defense", "french-f3-d4", "g3", "mistake"),
        ("french-defense", "french-f3", "f3", "mistake"),
        ("sicilian-defense", "sicilian-qh5", "Qh5", "too early"),
        ("sicilian-defense", "sicilian-qh5-qf3", "Qf3", "mistake"),
        ("sicilian-defense", "sicilian-qh5-qf3", "Bc4", "mistake"),
        ("sicilian-defense", "sicilian-qf3", "Qf3", "too early"),
        ("sicilian-defense", "sicilian-qf3", "exd5", "mistake"),
        ("sicilian-defense", "sicilian-qf3", "Qg3", "mistake"),
        ("sicilian-defense", "sicilian-qf3-nh3", "Nh3", "mistake"),
        ("sicilian-defense", "sicilian-qf3-nh3", "exd5", "mistake"),
        ("sicilian-defense", "sicilian-e5", "e5", "mistake"),
        ("sicilian-defense", "sicilian-nf3-e5", "e5", "mistake"),
        ("sicilian-defense", "sicilian-nf3-e5", "Nxd4", "mistake"),
        ("sicilian-defense", "sicilian-bc4-qh5", "Qh5", "mistake"),
        ("sicilian-defense", "sicilian-bc4-qh5-qh3", "Qh3", "mistake"),
        (
            "sicilian-defense",
            "sicilian-bc4-qh5-qh3",
            "exd5",
            "mistake",
        ),
        ("sicilian-defense", "sicilian-bc4-qh5-c3", "Qf3", "mistake"),
        ("sicilian-defense", "sicilian-nc6-ng5-qf3", "Qf3", "mistake"),
        ("sicilian-defense", "sicilian-nc6-ng5-qf3", "d4", "mistake"),
        (
            "sicilian-defense",
            "sicilian-nc6-ng5-castles",
            "O-O",
            "mistake",
        ),
        ("sicilian-defense", "sicilian-nc6-nc3-ng5", "Ng5", "mistake"),
        ("sicilian-defense", "sicilian-bc4-ng5", "Ng5", "mistake"),
        ("sicilian-defense", "sicilian-nc6-bc4-nc3", "Bg5", "mistake"),
        ("sicilian-defense", "sicilian-nc6-c3-d4", "cxd4", "mistake"),
        (
            "sicilian-defense",
            "sicilian-early-queen-qe3",
            "e5",
            "mistake",
        ),
        (
            "sicilian-defense",
            "sicilian-early-queen-qc3",
            "exf6",
            "mistake",
        ),
        (
            "sicilian-defense",
            "sicilian-smith-morra-cxd4",
            "cxd4",
            "mistake",
        ),
        ("sicilian-defense", "sicilian-d4-nf3-bc4", "Bc4", "mistake"),
        ("sicilian-defense", "sicilian-d4-nf3-bc4", "e5", "mistake"),
        ("sicilian-defense", "sicilian-alapin-f3", "f3", "mistake"),
        ("sicilian-defense", "sicilian-alapin-f3", "d4", "mistake"),
        ("sicilian-defense", "sicilian-bb5", "Bb3", "mistake"),
        ("sicilian-defense", "sicilian-bb5-ba4", "Ba4", "mistake"),
        ("sicilian-defense", "sicilian-f3", "f3", "mistake"),
        (
            "four-knights-game",
            "four-knights-nxd4-d6",
            "Nxd4",
            "mistake",
        ),
        ("four-knights-game", "four-knights-nxd4-c5", "c5", "mistake"),
        ("four-knights-game", "four-knights-d6-nd4", "Nd4", "mistake"),
        (
            "four-knights-game",
            "four-knights-bb4-nd4",
            "Nd4",
            "mistake",
        ),
        ("four-knights-game", "four-knights-d5", "d5", "mistake"),
        (
            "four-knights-game",
            "four-knights-early-bc5-bxd4",
            "Bxd4",
            "mistake",
        ),
        ("four-knights-game", "four-knights-nxd4-b6", "b6", "mistake"),
        (
            "four-knights-game",
            "four-knights-nxd4-b6",
            "Bc5",
            "mistake",
        ),
        (
            "four-knights-game",
            "four-knights-nxd4-be7",
            "Be7",
            "mistake",
        ),
        (
            "four-knights-game",
            "four-knights-nxd4-be7",
            "c5",
            "mistake",
        ),
        (
            "four-knights-game",
            "four-knights-early-bc5-nc6",
            "Nc6",
            "mistake",
        ),
        (
            "four-knights-game",
            "four-knights-early-bc5-qf6",
            "Qf6",
            "mistake",
        ),
        (
            "four-knights-game",
            "four-knights-early-bc5-bxf2-qf6",
            "Qf6+",
            "mistake",
        ),
        (
            "four-knights-game",
            "four-knights-early-bc5-bxf2-ng4",
            "Ng4",
            "mistake",
        ),
        (
            "four-knights-game",
            "four-knights-early-bb4-d6",
            "d6",
            "mistake",
        ),
        ("jobava-london", "jobava-nc6-nd7", "Nc6", "mistake"),
        ("jobava-london", "jobava-nc6-ne4", "Ne4", "mistake"),
        ("jobava-london", "jobava-nc6-ne4", "Qxd5", "mistake"),
        ("jobava-london", "jobava-nc6-ng4", "Qxd5", "mistake"),
        ("jobava-london", "jobava-c5-nc6", "Nc6", "mistake"),
        ("jobava-london", "jobava-g6-ng8", "Bg7", "mistake"),
        ("jobava-london", "jobava-e6-bb4-castles", "Bb4", "mistake"),
        ("jobava-london", "jobava-e6-bb4-castles", "O-O", "mistake"),
        ("jobava-london", "jobava-e6-bb4-ne4", "Ne4", "mistake"),
        ("jobava-london", "jobava-g6-nh5", "Nh5", "mistake"),
        ("stonewall-attack", "stonewall-fork", "Nxe5", "mistake"),
        ("stonewall-attack", "stonewall-c5-bg4", "Bxf3", "mistake"),
        ("stonewall-attack", "stonewall-bf5-nc6", "Nc6", "mistake"),
        ("stonewall-attack", "stonewall-bf5-nc6", "c6", "mistake"),
        (
            "stonewall-attack",
            "stonewall-early-nc6-bg4",
            "Ne4",
            "mistake",
        ),
        ("d4-other-replies", "d4-budapest-d6", "d6", "mistake"),
        ("d4-other-replies", "d4-budapest-d6", "f6", "mistake"),
        ("d4-other-replies", "d4-e6-b6", "d6", "mistake"),
        ("d4-other-replies", "d4-benoni-e5", "e5", "mistake"),
        (
            "d4-other-replies",
            "d4-english-defense-nf6",
            "Nf6",
            "mistake",
        ),
        (
            "d4-other-replies",
            "d4-english-defense-nf6",
            "O-O",
            "mistake",
        ),
        ("d4-other-replies", "d4-b6-g6", "g6", "mistake"),
        ("d4-other-replies", "d4-nc6-e5", "e5", "mistake"),
        ("d4-other-replies", "d4-e6-dxc4-nc6", "Nc6", "mistake"),
        ("d4-other-replies", "d4-c6-slav-bg4", "Bh5", "mistake"),
        ("d4-other-replies", "d4-c6-slav-bf5", "b6", "mistake"),
        ("hippopotamus-defense", "hippo-e5-nf3", "e5", "mistake"),
        ("hippopotamus-defense", "hippo-e5-nf3", "dxe5", "mistake"),
        ("hippopotamus-defense", "hippo-e5-f4", "Nxd4", "mistake"),
        ("hippopotamus-defense", "hippo-bc4-qf3", "Be3", "mistake"),
        ("hippopotamus-defense", "hippo-nc3-bc4-d3", "Bc4", "mistake"),
        ("hippopotamus-defense", "hippo-nc3-bc4-d3", "Be3", "mistake"),
        ("b3-replies", "b3-d3", "Ngf3", "mistake"),
        ("b3-replies", "b3-d3", "dxe4", "mistake"),
        ("b4-replies", "b4-nf3", "b4", "mistake"),
        ("nc3-replies", "nc3-d4-bf4", "Nf3", "mistake"),
        ("g4-replies", "g4-c4-cxd5", "g4", "mistake"),
        ("g4-replies", "g4-c3", "c3", "mistake"),
        ("g4-replies", "g4-c4-bxd5", "Bxd5", "mistake"),
        ("nh3-replies", "nh3-g3", "Nh3", "mistake"),
        ("nh3-replies", "nh3-g3", "O-O", "mistake"),
        ("nh3-replies", "nh3-f4", "f4", "mistake"),
        ("nh3-replies", "nh3-f4", "fxe5", "mistake"),
        ("italian-game", "italian-gunderam-h6", "Qxe4", "mistake"),
        ("italian-game", "italian-qh4", "Qh4", "mistake"),
        ("e4-other-replies", "e4-goldsmith-h3", "h5", "mistake"),
        ("e4-other-replies", "e4-goldsmith-h3", "h3", "mistake"),
        ("e4-other-replies", "e4-goldsmith-d5", "Qe6+", "mistake"),
    ] {
        let opening = opening(id);
        let line = opening.lines.iter().find(|l| l.id == line_id).unwrap();
        // Both sides may play the same move, such as castling.
        let explanations: Vec<_> = line
            .path
            .iter()
            .filter_map(|&node| opening.tree[node].position.last_move.as_ref())
            .filter(|m| m.san == error)
            .map(|m| m.explanation.as_str())
            .collect();
        assert!(
            explanations.iter().any(|text| text.contains(wording)),
            "{line_id}, {error}: {explanations:?}"
        );
    }
}

#[test]
fn every_opening_has_an_article_to_read() {
    for (id, article) in [
        ("italian-game", "Italian_Game"),
        ("e4-other-replies", "King%27s_Pawn_Game"),
        ("ruy-lopez", "Ruy_Lopez"),
        ("queens-gambit", "Queen%27s_Gambit"),
        ("london-system", "London_System"),
        ("kings-pawn-game", "Open_Game"),
        ("scandinavian-defense", "Scandinavian_Defense"),
        ("caro-kann-defense", "Caro%E2%80%93Kann_Defence"),
        ("queens-pawn-game", "Closed_Game"),
        ("scotch-game", "Scotch_Game"),
        ("slav-defense", "Slav_Defense"),
        ("sicilian-defense", "Sicilian_Defence"),
        ("french-defense", "French_Defence"),
        ("c4-replies", "English_Opening"),
        ("nf3-replies", "Zukertort_Opening"),
        ("e3-replies", "Van_%27t_Kruijs_Opening"),
        ("englund-gambit", "Englund_Gambit"),
        ("philidor-defense", "Philidor_Defence"),
        ("petrovs-defense", "Petrov%27s_Defence"),
        ("vienna-game", "Vienna_Game"),
        ("bishops-opening", "Bishop%27s_Opening"),
        ("kings-gambit", "King%27s_Gambit"),
        ("english-opening", "English_Opening"),
        ("pirc-defense", "Pirc_Defence"),
        ("modern-defense", "Modern_Defense"),
        ("kings-indian-defense", "King%27s_Indian_Defence"),
        ("alapin-variation", "Sicilian_Defence,_Alapin_Variation"),
        ("nimzo-indian-defense", "Nimzo-Indian_Defence"),
        ("dutch-defense", "Dutch_Defence"),
        ("four-knights-game", "Four_Knights_Game"),
        ("jobava-london", "London_System"),
        ("stonewall-attack", "Stonewall_Attack"),
        ("d4-other-replies", "Queen%27s_Pawn_Game"),
        ("hippopotamus-defense", "Hippopotamus_Defence"),
        ("g3-replies", "King%27s_Fianchetto_Opening"),
        ("b3-replies", "Nimzowitsch%E2%80%93Larsen_Attack"),
        ("f4-replies", "Bird%27s_Opening"),
        ("b4-replies", "Sokolsky_Opening"),
        ("nc3-replies", "Dunst_Opening"),
        ("g4-replies", "Grob%27s_Attack"),
        ("d3-replies", "Mieses_Opening"),
        ("nh3-replies", "Amar_Opening"),
    ] {
        let expected = format!("https://en.wikipedia.org/wiki/{article}");
        assert_eq!(opening(id).article, expected);
    }
}

#[test]
fn every_opening_shows_its_typical_position() {
    let expected = [
        ("italian-game", 5, "Bc4"),
        ("e4-other-replies", 1, "e4"),
        ("ruy-lopez", 5, "Bb5"),
        ("queens-gambit", 3, "c4"),
        ("london-system", 3, "Bf4"),
        ("kings-pawn-game", 2, "e5"),
        ("scandinavian-defense", 2, "d5"),
        ("caro-kann-defense", 2, "c6"),
        ("queens-pawn-game", 2, "d5"),
        ("scotch-game", 5, "d4"),
        ("slav-defense", 4, "c6"),
        ("sicilian-defense", 2, "c5"),
        ("french-defense", 2, "e6"),
        ("c4-replies", 1, "c4"),
        ("nf3-replies", 1, "Nf3"),
        ("e3-replies", 1, "e3"),
        ("englund-gambit", 2, "e5"),
        ("philidor-defense", 4, "d6"),
        ("petrovs-defense", 4, "Nf6"),
        ("vienna-game", 3, "Nc3"),
        ("bishops-opening", 3, "Bc4"),
        ("kings-gambit", 3, "f4"),
        ("english-opening", 1, "c4"),
        ("pirc-defense", 2, "d6"),
        ("modern-defense", 2, "g6"),
        ("kings-indian-defense", 2, "Nf6"),
        ("alapin-variation", 3, "c3"),
        ("nimzo-indian-defense", 4, "e6"),
        ("dutch-defense", 2, "f5"),
        ("four-knights-game", 5, "Nc3"),
        ("jobava-london", 5, "Bf4"),
        ("stonewall-attack", 7, "f4"),
        ("d4-other-replies", 3, "c4"),
        ("hippopotamus-defense", 8, "e6"),
        ("g3-replies", 1, "g3"),
        ("b3-replies", 1, "b3"),
        ("f4-replies", 1, "f4"),
        ("b4-replies", 1, "b4"),
        ("nc3-replies", 1, "Nc3"),
        ("g4-replies", 1, "g4"),
        ("d3-replies", 1, "d3"),
        ("nh3-replies", 1, "Nh3"),
    ];
    assert_eq!(trainer().openings().unwrap().len(), expected.len());
    for (id, shows, san) in expected {
        let opening = opening(id);
        let node = opening.lines[0].path[opening.shows];
        let last_move = opening.tree[node].position.last_move.as_ref();
        assert_eq!(
            (opening.shows, last_move.unwrap().san.as_str()),
            (shows, san)
        );
    }
}

/// Read on 2026-12-24, 2026-12-25 and 2026-12-29.
#[test]
fn every_opening_has_the_assessment_of_its_source() {
    const HOWELL: &str = "GM David Howell";
    use LearningCurve::*;
    let expected = [
        (
            "italian-game",
            Some((HOWELL, EasyToMedium, [400, 2000], "italian-game")),
        ),
        ("e4-other-replies", None),
        ("ruy-lopez", Some((HOWELL, High, [900, 2400], "ruy-lopez"))),
        (
            "queens-gambit",
            Some((HOWELL, Easy, [700, 2200], "queens-gambit")),
        ),
        (
            "london-system",
            Some((HOWELL, Easy, [500, 1800], "london-system")),
        ),
        ("kings-pawn-game", None),
        (
            "scandinavian-defense",
            Some((HOWELL, Moderate, [500, 2200], "scandinavian-defence")),
        ),
        (
            "caro-kann-defense",
            Some((HOWELL, Moderate, [600, 1800], "caro-kann")),
        ),
        ("queens-pawn-game", None),
        (
            "scotch-game",
            Some((HOWELL, Moderate, [500, 2200], "scotch-game")),
        ),
        (
            "slav-defense",
            Some(("Eirik Aarnes", ModerateToHigh, [1000, 2800], "slav-defence")),
        ),
        (
            "sicilian-defense",
            Some((HOWELL, High, [800, 1800], "sicilian-defence")),
        ),
        (
            "french-defense",
            Some((HOWELL, Moderate, [700, 2000], "french-defence")),
        ),
        ("c4-replies", None),
        ("nf3-replies", None),
        ("e3-replies", None),
        ("englund-gambit", None),
        ("philidor-defense", None),
        ("petrovs-defense", None),
        (
            "vienna-game",
            Some(("Eirik Aarnes", EasyToMedium, [800, 2400], "vienna-game")),
        ),
        ("bishops-opening", None),
        (
            "kings-gambit",
            Some((HOWELL, ModerateToHigh, [500, 2000], "kings-gambit")),
        ),
        (
            "english-opening",
            Some((HOWELL, EasyToStart, [800, 2400], "english-opening")),
        ),
        (
            "pirc-defense",
            Some(("Eirik Aarnes", ModerateToHigh, [1000, 2200], "pirc-defence")),
        ),
        (
            "modern-defense",
            Some((HOWELL, ModerateToHigh, [1000, 2600], "modern-defence")),
        ),
        (
            "kings-indian-defense",
            Some((HOWELL, High, [900, 2200], "kings-indian-defence")),
        ),
        ("alapin-variation", None),
        (
            "nimzo-indian-defense",
            Some((HOWELL, ModerateToHigh, [1000, 2800], "nimzo-indian-defence")),
        ),
        (
            "dutch-defense",
            Some((HOWELL, ModerateToHigh, [800, 2200], "dutch-defence")),
        ),
        ("four-knights-game", None),
        (
            "jobava-london",
            Some(("Eirik Aarnes", Easy, [400, 2500], "jobava-london")),
        ),
        ("stonewall-attack", None),
        ("d4-other-replies", None),
        ("hippopotamus-defense", None),
        ("g3-replies", None),
        ("b3-replies", None),
        ("f4-replies", None),
        ("b4-replies", None),
        ("nc3-replies", None),
        ("g4-replies", None),
        ("d3-replies", None),
        ("nh3-replies", None),
    ];
    assert_eq!(trainer().openings().unwrap().len(), expected.len());
    for (id, expected) in expected {
        let assessment = opening(id).assessment.clone().map(|assessment| {
            let page = assessment.page.rsplit('/').next().unwrap().to_owned();
            let ratings = assessment.ratings;
            (assessment.author, assessment.learning_curve, ratings, page)
        });
        let expected = expected.map(|(author, curve, ratings, page)| {
            (author.to_owned(), curve, ratings, page.to_owned())
        });
        assert_eq!(assessment, expected, "{id}");
    }
}

/// The name and the address of a source.
type Source = (&'static str, &'static str);

/// Read on 2026-12-24, 2026-12-25 and 2026-12-29.
#[test]
fn every_opening_names_who_recommends_it() {
    const CHESS_COM: Source = (
        "Chess.com",
        "https://www.chess.com/article/view/the-best-chess-openings-for-beginners",
    );
    const CHESS_COM_BLACK: Source = (
        "Chess.com",
        "https://www.chess.com/article/view/black-chess-openings-for-beginners",
    );
    const CHESSREPS: Source = (
        "Chessreps",
        "https://www.chessreps.com/openings/best-for-beginners",
    );
    const THEORIA: Source = (
        "Theoria",
        "https://theoriachess.app/articles/best-chess-openings-for-beginners",
    );
    const CHESS_365: Source = ("365Chess", "https://www.365chess.com/view/?p=17534");
    let expected: &[(&str, &[Source], Option<&str>)] = &[
        (
            "italian-game",
            &[CHESS_COM, CHESSREPS, THEORIA, CHESS_365],
            None,
        ),
        ("e4-other-replies", &[], None),
        ("ruy-lopez", &[CHESS_COM], None),
        ("queens-gambit", &[], None),
        ("london-system", &[CHESSREPS, THEORIA, CHESS_365], None),
        ("kings-pawn-game", &[THEORIA], None),
        (
            "scandinavian-defense",
            &[CHESS_COM_BLACK, CHESSREPS, CHESS_365],
            None,
        ),
        (
            "caro-kann-defense",
            &[CHESS_COM_BLACK, CHESSREPS, THEORIA],
            None,
        ),
        (
            "queens-pawn-game",
            &[CHESS_COM_BLACK, CHESSREPS, THEORIA],
            Some("Queen's Gambit Declined"),
        ),
        ("scotch-game", &[CHESSREPS], None),
        ("slav-defense", &[CHESS_COM_BLACK, CHESS_365], None),
        (
            "sicilian-defense",
            &[CHESS_COM_BLACK],
            Some("Accelerated Dragon"),
        ),
        ("french-defense", &[CHESS_COM, CHESSREPS], None),
        ("c4-replies", &[], None),
        ("nf3-replies", &[], None),
        ("e3-replies", &[], None),
        ("englund-gambit", &[], None),
        ("philidor-defense", &[], None),
        ("petrovs-defense", &[], None),
        ("vienna-game", &[], None),
        ("bishops-opening", &[], None),
        ("kings-gambit", &[], None),
        ("english-opening", &[], None),
        ("pirc-defense", &[], None),
        ("modern-defense", &[], None),
        ("kings-indian-defense", &[], None),
        ("alapin-variation", &[], None),
        ("nimzo-indian-defense", &[], None),
        ("dutch-defense", &[CHESS_COM_BLACK], Some("Stonewall Setup")),
        ("four-knights-game", &[], None),
        ("jobava-london", &[], None),
        ("stonewall-attack", &[], None),
        ("d4-other-replies", &[], None),
        ("hippopotamus-defense", &[], None),
        ("g3-replies", &[], None),
        ("b3-replies", &[], None),
        ("f4-replies", &[], None),
        ("b4-replies", &[], None),
        ("nc3-replies", &[], None),
        ("g4-replies", &[], None),
        ("d3-replies", &[], None),
        ("nh3-replies", &[], None),
    ];
    assert_eq!(trainer().openings().unwrap().len(), expected.len());
    for &(id, sources, name) in expected {
        let opening = opening(id);
        let recommendations: Vec<_> = opening
            .recommendations
            .iter()
            .map(|by| (by.source.as_str(), by.page.as_str()))
            .collect();
        assert_eq!(recommendations, sources, "{id}");
        assert_eq!(opening.recommended_as.as_deref(), name, "{id}");
    }
}

#[test]
fn every_opening_has_numbers() {
    let mut trainer = trainer();
    trainer.set_level(Level::Improving).unwrap();
    for opening in trainer.openings().unwrap() {
        let guide = trainer.guide(&opening.id).unwrap();
        // The replies to the first position where the opponent moves come first.
        assert!(guide.replies[0].percent.is_some(), "{}", opening.id);
    }
}

/// Taking the knight at once loses the queen after c5 or Qh4, and the Line only
/// shows one of them.
#[test]
fn the_scotch_line_that_wins_a_knight_warns_about_the_queen() {
    let opening = opening("scotch-game");
    let mut lines = opening.lines.iter();
    let line = lines.find(|line| line.id == "scotch-trade-nf6").unwrap();
    let mut moves = line
        .path
        .iter()
        .filter_map(|&node| opening.tree[node].position.last_move.as_ref());
    let explanation = &moves.find(|played| played.san == "g4").unwrap().explanation;
    for word in ["c5", "Qh4", "queen"] {
        assert!(explanation.contains(word), "{explanation}");
    }
}
