mod common;

use common::trainer;
use trainer::{Opening, RegisterGroup, Side};

fn opening(id: &str) -> Opening {
    trainer()
        .opening(id)
        .unwrap_or_else(|| panic!("{id} is not in the register"))
        .clone()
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

fn assert_opening(id: &str, name: &str, eco: &str, expected: &[(&str, &str)]) {
    let opening = opening(id);
    assert_eq!((opening.name.as_str(), opening.eco.as_str()), (name, eco));
    assert_eq!(opening.side, Side::White);
    assert_eq!(opening.group, RegisterGroup::White);
    let expected: Vec<_> = expected
        .iter()
        .map(|&(name, moves)| (name, moves.to_owned()))
        .collect();
    assert_eq!(lines(&opening), expected);
}

#[test]
fn the_italian_game_has_its_lines() {
    assert_opening(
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
                "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 d5 exd5 Nxd5 Nxf7",
            ),
            (
                "Polerio Defense",
                "e4 e5 Nf3 Nc6 Bc4 Nf6 Ng5 d5 exd5 Na5 Bb5+ c6 dxc6",
            ),
            ("Philidor Defense", "e4 e5 Nf3 d6 d4 exd4 Nxd4 Nf6 Nc3"),
        ],
    );
}

#[test]
fn the_ruy_lopez_has_its_lines() {
    assert_opening(
        "ruy-lopez",
        "Ruy Lopez",
        "C60",
        &[
            ("Morphy Defense", "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6 O-O Be7 Re1"),
            (
                "Berlin Defense",
                "e4 e5 Nf3 Nc6 Bb5 Nf6 O-O Nxe4 Re1 Nd6 Nxe5",
            ),
            ("Steinitz Defense", "e4 e5 Nf3 Nc6 Bb5 d6 d4 Bd7 Nc3"),
        ],
    );
}

#[test]
fn the_queens_gambit_has_its_lines() {
    assert_opening(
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
                "d4 d5 c4 dxc4 e3 Nf6 Bxc4 e6 Nf3",
            ),
            (
                "Queen's Gambit Accepted, with b5",
                "d4 d5 c4 dxc4 e3 b5 a4 c6 axb5 cxb5 Qf3",
            ),
            ("Slav Defense", "d4 d5 c4 c6 Nf3 Nf6 Nc3 dxc4 a4 Bf5 e3"),
        ],
    );
}

#[test]
fn the_london_system_has_its_lines() {
    assert_opening(
        "london-system",
        "London System",
        "A48",
        &[
            (
                "London System, with c5",
                "d4 d5 Bf4 Nf6 e3 c5 c3 Nc6 Nd2 e6 Ngf3",
            ),
            (
                "London System, with e6",
                "d4 d5 Bf4 Nf6 e3 e6 Nf3 Bd6 Bg3 O-O Bd3",
            ),
            (
                "London System, with g6",
                "d4 Nf6 Bf4 g6 e3 Bg7 Nf3 O-O Be2 d6 O-O",
            ),
        ],
    );
}

/// The clear errors by the opponent that Stockfish 19 found when the White
/// Openings were added. Extend the list when a new Line relies on one.
#[test]
fn lines_that_rely_on_an_opponents_error_say_so() {
    for (id, line_id, error) in [
        ("italian-game", "italian-fried-liver", "Nxd5"),
        ("queens-gambit", "queens-gambit-accepted-b5", "b5"),
        ("queens-gambit", "queens-gambit-accepted-b5", "cxb5"),
    ] {
        let opening = opening(id);
        let line = opening.lines.iter().find(|l| l.id == line_id).unwrap();
        let explanation = line
            .path
            .iter()
            .filter_map(|&node| opening.tree[node].position.last_move.as_ref())
            .find(|m| m.san == error)
            .map(|m| m.explanation.as_str())
            .unwrap();
        assert!(explanation.contains("mistake"), "{error}: {explanation}");
    }
}
