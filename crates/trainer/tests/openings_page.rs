mod common;

use common::{learn, trainer};
use trainer::{AgainstE4, Amount, Level, OpeningSummary, RegisterGroup, Trainer};

const FOR_BEGINNERS: [&str; 6] = [
    "italian-game",
    "london-system",
    "scandinavian-defense",
    "caro-kann-defense",
    "queens-pawn-game",
    "french-defense",
];
const FOR_IMPROVING: [&str; 10] = [
    "scotch-game",
    "vienna-game",
    "queens-gambit",
    "english-opening",
    "ruy-lopez",
    "sicilian-defense",
    "slav-defense",
    "dutch-defense",
    "jobava-london",
    "kings-pawn-game",
];

fn summary(trainer: &Trainer, id: &str) -> OpeningSummary {
    let openings = trainer.openings().unwrap();
    openings.into_iter().find(|o| o.id == id).unwrap()
}

/// The ids of the Openings that are not folded, in alphabetical order.
fn shown(trainer: &Trainer) -> Vec<String> {
    let openings = trainer.openings().unwrap();
    let shown = openings.into_iter().filter(|o| !o.is_folded);
    let mut ids: Vec<_> = shown.map(|o| o.id).collect();
    ids.sort();
    ids
}

fn sorted(ids: &[&[&str]]) -> Vec<String> {
    let mut ids: Vec<_> = ids.concat().into_iter().map(str::to_owned).collect();
    ids.sort();
    ids
}

/// Lines suggested, those of them that are learned, and all that are learned.
fn counts(trainer: &Trainer, id: &str) -> (usize, usize, usize) {
    let o = summary(trainer, id);
    (o.suggested_lines, o.learned_suggested, o.learned_lines)
}

#[test]
fn each_level_shows_the_openings_that_suit_it() {
    let mut trainer = trainer();
    // It is in the course.
    let others = ["e4-other-replies"];
    assert_eq!(shown(&trainer), sorted(&[&FOR_BEGINNERS, &others]));
    trainer.set_level(Level::Improving).unwrap();
    assert_eq!(
        shown(&trainer),
        sorted(&[&FOR_BEGINNERS, &FOR_IMPROVING, &others])
    );
    trainer.set_level(Level::Experienced).unwrap();
    assert_eq!(shown(&trainer).len(), 42, "nothing is folded");
}

#[test]
fn the_amount_does_not_change_which_openings_are_shown() {
    let mut trainer = trainer();
    let before = shown(&trainer);
    trainer.set_amount(Amount::Everything).unwrap();
    assert_eq!(shown(&trainer), before);
}

#[test]
fn a_started_opening_is_shown_at_every_level() {
    let mut trainer = trainer();
    assert!(summary(&trainer, "ruy-lopez").is_folded);
    learn(&mut trainer, "ruy-lopez-berlin");
    for level in Level::ALL {
        trainer.set_level(level).unwrap();
        assert!(!summary(&trainer, "ruy-lopez").is_folded, "{level:?}");
    }
}

#[test]
fn both_openings_against_e4_are_shown_whichever_is_in_the_course() {
    let mut trainer = trainer();
    let before = shown(&trainer);
    trainer.set_against_e4(AgainstE4::CaroKannDefense).unwrap();
    assert_eq!(shown(&trainer), before);
}

#[test]
fn openings_are_counted_against_the_lines_the_app_suggests() {
    let mut trainer = trainer();
    assert_eq!(counts(&trainer, "scandinavian-defense"), (5, 0, 0));
    assert_eq!(counts(&trainer, "sicilian-defense"), (5, 0, 0));
    trainer.set_level(Level::Improving).unwrap();
    assert_eq!(counts(&trainer, "scandinavian-defense"), (10, 0, 0));
    trainer.set_amount(Amount::ALittle).unwrap();
    assert_eq!(counts(&trainer, "scandinavian-defense"), (5, 0, 0));
    trainer.set_amount(Amount::Everything).unwrap();
    let all = summary(&trainer, "scandinavian-defense").lines;
    assert_eq!(counts(&trainer, "scandinavian-defense"), (all, 0, 0));
    let guide = trainer.guide("scandinavian-defense").unwrap();
    assert_eq!(guide.suggested_lines, all);
}

#[test]
fn openings_that_share_a_step_share_its_lines() {
    let mut trainer = trainer();
    let suggested = |trainer: &Trainer, id: &str| summary(trainer, id).suggested_lines;
    assert_eq!(suggested(&trainer, "italian-game"), 4);
    assert_eq!(suggested(&trainer, "e4-other-replies"), 1);
    trainer.set_level(Level::Improving).unwrap();
    let both = suggested(&trainer, "italian-game") + suggested(&trainer, "e4-other-replies");
    assert_eq!(both, 10);
}

#[test]
fn lines_beyond_the_suggested_ones_do_not_move_the_goal() {
    let mut trainer = trainer();
    let order = trainer.guide("caro-kann-defense").unwrap().learning_order;
    learn(&mut trainer, &order[7]);
    assert_eq!(counts(&trainer, "caro-kann-defense"), (5, 0, 1));
    for line in &order[..5] {
        learn(&mut trainer, line);
    }
    assert_eq!(counts(&trainer, "caro-kann-defense"), (5, 5, 6));
}

#[test]
fn an_opening_tells_the_lowest_level_it_suits_unless_it_is_an_answer() {
    let mut trainer = trainer();
    for level in Level::ALL {
        trainer.set_level(level).unwrap();
        let suits = |id: &str| summary(&trainer, id).suits;
        assert_eq!(suits("italian-game"), Some(Level::Beginner));
        assert_eq!(suits("french-defense"), Some(Level::Beginner));
        assert_eq!(suits("english-opening"), Some(Level::Improving));
        // Hard to learn, but one source recommends it for beginners.
        assert_eq!(suits("ruy-lopez"), Some(Level::Improving));
        assert_eq!(suits("pirc-defense"), Some(Level::Experienced));
        // The sources say nothing about it.
        assert_eq!(suits("bishops-opening"), None);
        // It is in the course for beginners.
        assert_eq!(suits("e4-other-replies"), None);
    }
}

fn in_group(trainer: &Trainer, group: RegisterGroup) -> Vec<String> {
    let openings = trainer.openings().unwrap();
    let members = openings.into_iter().filter(|o| o.group == group);
    members.map(|o| o.id).collect()
}

#[test]
fn the_most_played_at_the_level_come_first() {
    let mut trainer = trainer();
    let vs_e4 = |trainer: &Trainer| in_group(trainer, RegisterGroup::BlackVsE4);
    assert_eq!(
        vs_e4(&trainer),
        [
            "kings-pawn-game",
            "scandinavian-defense",
            "french-defense",
            "sicilian-defense",
            "caro-kann-defense",
            "pirc-defense",
            "modern-defense",
            "hippopotamus-defense"
        ]
    );
    trainer.set_level(Level::Experienced).unwrap();
    assert_eq!(
        vs_e4(&trainer),
        [
            "kings-pawn-game",
            "sicilian-defense",
            "french-defense",
            "scandinavian-defense",
            "caro-kann-defense",
            "pirc-defense",
            "modern-defense",
            "hippopotamus-defense"
        ]
    );
}

#[test]
fn answers_to_particular_moves_come_last_and_tell_what_they_answer() {
    let trainer = trainer();
    let openings = trainer.openings().unwrap();
    let white = openings.iter().filter(|o| o.group == RegisterGroup::White);
    let white: Vec<_> = white.map(|o| (&o.id[..], o.answers.as_deref())).collect();
    assert_eq!(
        white,
        [
            ("italian-game", None),
            ("bishops-opening", None),
            ("four-knights-game", None),
            ("london-system", None),
            ("vienna-game", None),
            ("queens-gambit", None),
            ("scotch-game", None),
            ("ruy-lopez", None),
            ("english-opening", None),
            ("kings-gambit", None),
            ("jobava-london", None),
            ("stonewall-attack", None),
            ("e4-other-replies", Some("anything but 1...e5")),
            ("petrovs-defense", Some("1. e4 e5 2. Nf3 Nf6")),
            ("philidor-defense", Some("1. e4 e5 2. Nf3 d6")),
            ("englund-gambit", Some("1. d4 e5")),
            ("d4-other-replies", Some("anything but 1...d5")),
            ("alapin-variation", Some("1. e4 c5")),
        ]
    );
    let others = openings
        .iter()
        .filter(|o| o.group == RegisterGroup::BlackVsOther);
    let others: Vec<_> = others.map(|o| o.answers.as_deref().unwrap()).collect();
    assert_eq!(
        others,
        [
            "1. Nf3", "1. e3", "1. c4", "1. g3", "1. d3", "1. f4", "1. Nc3", "1. b3", "1. g4",
            "1. b4", "1. Nh3"
        ]
    );
}

#[test]
fn search_finds_openings_that_are_folded() {
    let trainer = trainer();
    assert!(summary(&trainer, "ruy-lopez").is_folded);
    assert_eq!(trainer.search("ruy lopez")[0].opening, "ruy-lopez");
}

#[test]
fn what_suits_the_level_is_suggested_first_after_the_course() {
    let mut trainer = trainer();
    let mut openings = vec![];
    while let Some(next) = trainer.start_screen().unwrap().line_to_learn {
        learn(&mut trainer, &next.line);
        if !openings.contains(&next.opening) {
            openings.push(next.opening);
        }
        if openings.len() > 7 {
            break;
        }
    }
    assert_eq!(
        openings[4..],
        [
            "london-system",
            "french-defense",
            "caro-kann-defense",
            "bishops-opening"
        ]
    );
}
