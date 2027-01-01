use maia::{BYTES, Maia};

/// A model where nothing is better than anything else.
fn empty() -> Maia {
    Maia::read(&vec![0; BYTES as usize]).unwrap()
}

#[test]
fn a_file_of_another_size_is_not_read() {
    assert!(Maia::read(&[]).is_none());
    assert!(Maia::read(&vec![0; BYTES as usize - 1]).is_none());
}

#[test]
fn every_legal_move_gets_a_chance() {
    let maia = empty();
    for (position, count, some) in [
        // Both ways to castle, from both sides of the board.
        ("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", 26, ["e1g1", "e1c1"]),
        ("r3k2r/8/8/8/8/8/8/R3K2R b KQkq - 0 1", 26, ["e8g8", "e8c8"]),
        ("8/5k2/8/8/8/2K5/p7/1R6 b - - 0 40", 16, ["a2a1n", "a2b1q"]),
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 2", 7, ["e5d6", "e5e6"]),
    ] {
        let chances = maia.chances(position, 1300).unwrap();
        assert_eq!(chances.len(), count, "{position}");
        for (uci, chance) in &chances {
            assert!((chance - 1.0 / count as f64).abs() < 1e-6, "{uci}");
        }
        for uci in some {
            assert!(chances.iter().any(|(one, _)| one == uci), "{uci}");
        }
    }
}

#[test]
fn a_position_without_moves_has_no_chances() {
    let maia = empty();
    let mate = "rnb1kbnr/pppp1ppp/8/4p3/6Pq/5P2/PPPPP2P/RNBQKBNR w KQkq - 1 3";
    assert_eq!(maia.chances(mate, 900), Some(vec![]));
    assert_eq!(maia.chances("8/8/8/8/8/8/8/8 w - - 0 1", 900), None);
    assert_eq!(maia.chances("nonsense", 900), None);
}

/// The answers of the makers' own program. Run it by hand:
/// `MAIA=/path/to/maia3-5m.pt cargo test -p maia -- --ignored`.
#[test]
#[ignore = "needs the model"]
fn the_model_answers_as_in_the_makers_program() {
    let file = std::env::var("MAIA").expect("MAIA names the file");
    let maia = Maia::read(&std::fs::read(file).unwrap()).unwrap();
    for (position, rating, expected) in [
        (
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
            1050,
            [("e2e4", 0.67686), ("d2d4", 0.21523), ("e2e3", 0.02358)],
        ),
        (
            "r3k2r/pppq1ppp/2npbn2/2b1p3/2B1P3/2NPBN2/PPPQ1PPP/R3K2R b KQkq - 0 8",
            1300,
            [("c5e3", 0.2116), ("e6c4", 0.17127), ("e8c8", 0.17012)],
        ),
        (
            "8/5k2/8/8/8/2K5/p7/1R6 b - - 0 40",
            2050,
            [("a2b1q", 0.93454), ("a2b1r", 0.02162), ("a2b1n", 0.01277)],
        ),
    ] {
        let chances = maia.chances(position, rating).unwrap();
        for (uci, expected) in expected {
            let (_, chance) = chances.iter().find(|(one, _)| one == uci).unwrap();
            assert!((chance - expected).abs() < 1e-4, "{uci}: {chance}");
        }
    }
}
