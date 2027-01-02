//! What attacks and defends what, from the pieces on the board.

use trainer::{PlacedPiece, Relation, SquareMove, relations};

/// The pieces written as `wNe5 bKe8`.
fn pieces(text: &str) -> Vec<PlacedPiece> {
    let read = |it: &str| PlacedPiece {
        piece: it[..2].to_owned(),
        square: it[2..].to_owned(),
    };
    text.split(' ').map(read).collect()
}

fn on(all: Option<Vec<Relation>>, square: &str) -> Relation {
    let mut all = all.unwrap().into_iter();
    all.find(|it| it.square == square)
        .unwrap_or_else(|| panic!("nothing on {square}"))
}

fn relation(text: &str, square: &str) -> Relation {
    on(relations(&pieces(text), None), square)
}

/// How the piece on `square` is after a move written as `e2e4`.
fn after(text: &str, played: &str, square: &str) -> Relation {
    let played = SquareMove {
        from: played[..2].to_owned(),
        to: played[2..].to_owned(),
    };
    on(relations(&pieces(text), Some(&played)), square)
}

#[test]
fn each_kind_of_piece_attacks_as_it_moves() {
    for (text, from, attacked) in [
        ("wPe4 bPd5 bPe5 bPf5 bPd3", "e4", vec!["d5", "f5"]),
        ("bPe5 wPd4 wPe4 wPf4 wPd6", "e5", vec!["d4", "f4"]),
        ("wNe4 bPf6 bPe5 bPc3", "e4", vec!["f6", "c3"]),
        ("wBe4 bPh7 bPe5 bPb1", "e4", vec!["h7", "b1"]),
        ("wRe4 bPe8 bPd5 bPa4", "e4", vec!["e8", "a4"]),
        ("wQe4 bPe8 bPh7 bPf6", "e4", vec!["e8", "h7"]),
        ("wKe4 bPe5 bPd3 bPe6", "e4", vec!["e5", "d3"]),
    ] {
        assert_eq!(relation(text, from).attacks, attacked, "{text}");
    }
}

#[test]
fn own_pieces_are_defended_and_enemies_attacked() {
    let knight = relation("wNe5 wPd4 wRe1 bPd6 bBg7", "e5");
    assert_eq!((knight.attacked_by, knight.defended_by), (2, 2));
    assert_eq!(relation("wNe5 wPd4", "d4").defends, ["e5"]);
}

#[test]
fn a_slider_stops_at_the_first_piece() {
    let text = "wRe1 wRe2 bPe5 bPe7";
    assert_eq!(relation(text, "e5").attacked_by, 1);
    assert_eq!(relation(text, "e7").attacked_by, 0);
    assert_eq!(relation(text, "e1").defends, ["e2"]);
}

#[test]
fn a_pinned_piece_counts() {
    assert_eq!(relation("wKe1 wNe2 bRe8 bPd4", "d4").attacked_by, 1);
}

#[test]
fn a_king_attacks_and_defends_but_is_never_defended() {
    let text = "wKe1 wPe2 wRh1 bPd2";
    assert_eq!(relation(text, "e2").defended_by, 1);
    assert_eq!(relation(text, "d2").attacked_by, 1);
    assert_eq!(relation(text, "e1").defended_by, 0);
    assert_eq!(relation(text, "e1").attacked_by, 1);
    assert!(relation(text, "h1").defends.is_empty());
}

#[test]
fn shows_how_it_is_after_a_move() {
    let taken = "wRe1 bPe5 bPd6 bPe7";
    let rook = after(taken, "e1e5", "e5");
    assert_eq!(rook.attacks, ["e7"]);
    assert_eq!((rook.attacked_by, rook.defended_by), (1, 0));
    assert_eq!(relations(&pieces(taken), None).unwrap().len(), 4);
}

#[test]
fn castling_moves_the_rook() {
    for (text, played, rook, target) in [
        ("wKe1 wRh1 bPf7", "e1g1", "f1", "f7"),
        ("bKe8 bRa8 wPd2", "e8c8", "d8", "d2"),
    ] {
        assert_eq!(after(text, played, rook).attacks, [target]);
    }
}

#[test]
fn en_passant_removes_the_pawn() {
    let text = "wPe5 bPd5 wRd1 bRd8";
    // The rook on d1 now sees as far as the pawn on d6.
    assert_eq!(after(text, "e5d6", "d6").defended_by, 1);
}

#[test]
fn a_pawn_on_the_last_rank_becomes_a_queen() {
    assert_eq!(after("wPa7 bRh8", "a7a8", "a8").attacks, ["h8"]);
    assert_eq!(after("wPa7 bRh8", "a7a8", "a8").piece, "wQ");
    assert_eq!(after("bPa2 wRh1", "a2a1", "a1").attacks, ["h1"]);
}

#[test]
fn what_makes_no_sense_gives_nothing() {
    for text in ["wXe4", "xNe4", "wNe9", "wNe4 bNe4", "wéa1"] {
        let pieces = text.split(' ').map(|it| {
            let (piece, square) = it.split_at(it.len() - 2);
            PlacedPiece {
                piece: piece.to_owned(),
                square: square.to_owned(),
            }
        });
        assert_eq!(relations(&pieces.collect::<Vec<_>>(), None), None, "{text}");
    }
    let played = |from: &str, to: &str| SquareMove {
        from: from.to_owned(),
        to: to.to_owned(),
    };
    for played in [played("e5", "e6"), played("e4", "?")] {
        assert_eq!(relations(&pieces("wNe4"), Some(&played)), None);
    }
}
