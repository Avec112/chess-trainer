mod common;

use common::{trainer, trainer_with_whole_lines};
use trainer::{SearchResult, Trainer};

fn ids(trainer: &Trainer, query: &str) -> Vec<String> {
    let results = trainer.search(query).into_iter();
    results.map(|result| result.opening).collect()
}

/// The name of the Line a search leads to in the only Opening it finds.
fn line(trainer: &Trainer, query: &str) -> Option<String> {
    let results = trainer.search(query);
    let [SearchResult { opening, line }] = &results[..] else {
        panic!("{query} finds {results:?}");
    };
    let lines = &trainer.opening(opening).unwrap().lines;
    line.map(|index| lines[index].name.clone())
}

#[test]
fn an_opening_is_found_by_any_part_of_its_name() {
    let trainer = trainer();
    for query in [
        "sicilian",
        "SICIL",
        "  Sicilian   Defense ",
        "defense sicilian",
    ] {
        let found = ids(&trainer, query);
        assert_eq!(
            found,
            ["alapin-variation", "sicilian-defense", "e4-other-replies"],
            "{query}"
        );
    }
    assert_eq!(ids(&trainer, "caro kann")[0], "caro-kann-defense");
    assert_eq!(
        ids(&trainer, "english"),
        ["english-opening", "d4-other-replies", "c4-replies"]
    );
    assert_eq!(
        ids(&trainer, "queens gambit"),
        [
            "queens-gambit",
            "d4-other-replies",
            "queens-pawn-game",
            "nf3-replies"
        ]
    );
    assert_eq!(
        ids(&trainer, "queen’s gambit"),
        ids(&trainer, "queen's gambit")
    );
}

#[test]
fn an_opening_is_found_by_its_eco_code() {
    let trainer = trainer();
    assert_eq!(ids(&trainer, "b20"), ["sicilian-defense"]);
    assert_eq!(ids(&trainer, "c50"), ["italian-game"]);
}

#[test]
fn a_line_is_found_by_its_name() {
    let trainer = trainer();
    assert_eq!(line(&trainer, "fried"), Some("Fried Liver Attack".into()));
    assert_eq!(
        line(&trainer, "bowdler attack with"),
        Some("Bowdler Attack, with Qf3".into())
    );
    assert_eq!(
        line(&trainer, "french tarrasch"),
        Some("Tarrasch Variation".into())
    );
    assert_eq!(line(&trainer, "b20"), None, "the Opening itself is meant");
}

#[test]
fn openings_are_found_by_their_first_moves() {
    let trainer = trainer_with_whole_lines();
    let sicilian = ["alapin-variation", "sicilian-defense", "e4-other-replies"];
    for query in ["e4 c5", "1. e4 c5", "1.e4 c5", "E4 C5"] {
        let mut found = ids(&trainer, query);
        found.sort_by_key(|id| sicilian.iter().position(|other| other == id));
        assert_eq!(found, sicilian, "{query}");
    }
    assert_eq!(
        ids(&trainer, "1. e4 e5 2. Nf3 Nc6 3. Bb5"),
        ["ruy-lopez", "kings-pawn-game"]
    );
    assert_eq!(
        ids(&trainer, "e4 e5 nf3 nc6 bb"),
        ["ruy-lopez", "kings-pawn-game"]
    );
    assert!(ids(&trainer, "e4 c5 a3").is_empty());
}

#[test]
fn signs_and_move_numbers_do_not_matter() {
    let trainer = trainer();
    let scotch = "e4 e5 Nf3 Nc6 d4 d6 dxe5 dxe5";
    assert_eq!(ids(&trainer, &format!("{scotch} Qxd8")), ["scotch-game"]);
    assert_eq!(ids(&trainer, &format!("{scotch} Qxd8+")), ["scotch-game"]);
    assert_eq!(
        ids(&trainer, "1. e4 c6 2. d4 d5 3. e5"),
        ["caro-kann-defense"]
    );
    let castled = "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6";
    assert_eq!(
        ids(&trainer, &format!("{castled} 0-0")),
        ids(&trainer, &format!("{castled} O-O"))
    );
}

#[test]
fn an_empty_search_finds_nothing() {
    for query in ["", "   ", "1.", "+", "no such opening"] {
        assert!(trainer().search(query).is_empty(), "{query}");
    }
}
