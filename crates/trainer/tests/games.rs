mod common;

use common::{learn, opening, trainer, trainer_with, trainer_with_whole_lines};
use trainer::{
    Amount, Focus, Game, GameCounts, GameReport, GameResult, OpeningInGames, RegisterGroup,
    Results, Side, Trainer, opening_name,
};

fn game<'a>(side: Side, moves: &'a str, opening: &'a str) -> Game<'a> {
    Game {
        side,
        moves,
        opening: Some(opening),
        result: GameResult::Won,
        played_on: None,
    }
}

fn white(moves: &str) -> Game<'_> {
    game(Side::White, moves, "Some Opening: Some Variation")
}

fn black(moves: &str) -> Game<'_> {
    game(Side::Black, moves, "Some Opening: Some Variation")
}

fn report(trainer: &Trainer, games: &[(usize, Game)]) -> GameReport {
    let games = games
        .iter()
        .flat_map(|&(times, game)| std::iter::repeat_n(game, times));
    trainer.game_report(&trainer.count_games(games)).unwrap()
}

/// The only opening in the games.
fn only(trainer: &Trainer, game: Game) -> OpeningInGames {
    let mut openings = report(trainer, &[(1, game)]).openings;
    assert_eq!(openings.len(), 1);
    openings.remove(0)
}

fn id(trainer: &Trainer, game: Game) -> Option<String> {
    only(trainer, game).id
}

/// How many games the player and the opponent left first.
fn left(trainer: &Trainer, game: Game) -> (u32, u32) {
    let opening = only(trainer, game);
    (opening.left_by_player, opening.left_by_opponent)
}

#[test]
fn a_game_belongs_to_the_opening_it_reaches_last() {
    let trainer = trainer_with_whole_lines();
    for (game, opening) in [
        (white("e4 e5 Nf3 Nc6 Bc4 Bc5"), Some("italian-game")),
        (white("e4 e5 Nf3 Nc6 Bb5 a6"), Some("ruy-lopez")),
        (white("e4 e5 Nf3 Nc6 d4 exd4"), Some("scotch-game")),
        (white("e4 c5 Nf3 d6"), Some("e4-other-replies")),
        (white("e4 c5 c3 d5"), Some("alapin-variation")),
        (black("e4 c6 d4 d5"), Some("caro-kann-defense")),
        (black("d4 d5 c4 e6"), Some("queens-pawn-game")),
        (black("d4 d5 c4 c6"), Some("slav-defense")),
        (white("e4 e5 f4 exf4"), Some("kings-gambit")),
        (white("e4 e5 Nc3 Nf6"), Some("vienna-game")),
        (white("e4 e5 Bc4 Nf6"), Some("bishops-opening")),
        (white("e4 e5 Bc4 Nc6 Nf3 Nf6"), Some("italian-game")),
        (white("c4 e5 Nc3 Nf6"), Some("english-opening")),
        (white("e4 e5 d4 exd4"), None),
        (black("e4 g6 d4 Bg7"), Some("modern-defense")),
        (black("e4 d6 d4 Nf6"), Some("pirc-defense")),
        (black("d4 Nf6 c4 g6"), Some("kings-indian-defense")),
        (black("d4 Nf6 c4 e6"), Some("nimzo-indian-defense")),
        (black("d4 f5 c4 Nf6"), Some("dutch-defense")),
        (black("e4 Nf6 e5 Nd5"), None),
        (black("e4 c5 Nf3 d6"), Some("sicilian-defense")),
        (black("e4 e6 d4 d5"), Some("french-defense")),
        (white("e4 c6 d4 d5 c4 Nf6"), Some("e4-other-replies")),
        (black("e4 e5 Nf3 Nc6 Bc4 Bc5"), Some("kings-pawn-game")),
        (black("c4 e5 Nc3 Nf6"), Some("c4-replies")),
        (black("c4 Nf6 Nc3 g6"), Some("c4-replies")),
        (black("Nf3 d5 g3 Nf6"), Some("nf3-replies")),
        (black("Nf3 d5 d4 Nf6 c4 e6"), Some("nf3-replies")),
        (black("e3 e5 d4 exd4"), Some("e3-replies")),
        (black("f4 d5 Nf3 g6"), Some("f4-replies")),
        (black("h4 d5 h5 Nf6"), None),
    ] {
        assert_eq!(id(&trainer, game).as_deref(), opening, "{}", game.moves);
    }
}

/// The typical position is only in the Lines where the opponent answers as usual.
#[test]
fn a_game_in_the_lines_belongs_to_the_opening_without_its_typical_position() {
    let trainer = trainer_with_whole_lines();
    for (game, opening) in [
        (white("d4 e6 Bf4 c5 e3 Nf6"), Some("london-system")),
        (white("d4 b6 Bf4 Bb7 e3 g6"), Some("london-system")),
        (white("d4 Nf6 Bf4 d6"), Some("london-system")),
        (white("d4 e6 c4 b6"), Some("d4-other-replies")),
        (white("d4 e6 e4 d5"), Some("e4-other-replies")),
        (white("e4 e5 Nf3 d5 exd5 e4"), Some("italian-game")),
        (white("e4 e5 Nf3 d6 d4 exd4"), Some("philidor-defense")),
        // The player leaves before anything belongs to one Opening.
        (white("e4 e5 Nf3 Nc6 h3 Nf6"), None),
        (white("d4 e6 h3 d5"), None),
    ] {
        assert_eq!(id(&trainer, game).as_deref(), opening, "{}", game.moves);
    }
}

#[test]
fn the_one_who_leaves_the_lines_first_is_counted() {
    let file = opening(
        "white",
        &[("a", "e4 e5 Nf3 Nc6 Bc4"), ("b", "e4 e5 Nf3 d6 d4")],
    );
    let trainer = trainer_with(&[&file]).unwrap();
    assert_eq!(left(&trainer, white("e4 e5 d4 Nc6 Nf3 h6")), (1, 0));
    assert_eq!(left(&trainer, white("e4 e5 Nf3 Nf6 a3")), (0, 1));
    assert_eq!(
        left(&trainer, white("e4 e5 Nf3 d6 d4 exd4")),
        (0, 0),
        "to the end"
    );
    assert_eq!(left(&trainer, white("e4 e5 Nf3")), (0, 0), "ended early");
}

/// The Opening is about White's first move, so any reply is a choice in it.
#[test]
fn a_player_who_answers_the_first_move_otherwise_has_left_the_lines() {
    let file = opening("black", &[("a", "c4 e5 Nc3 Nf6")]);
    let trainer = trainer_with(&[&file]).unwrap();
    assert_eq!(left(&trainer, black("c4 c5 Nc3 Nc6")), (1, 0));
    assert_eq!(left(&trainer, black("c4 e5 g3 Nf6")), (0, 1));
}

/// The opponent's move is in the Lines of this Opening only, so it is the one the
/// player left.
#[test]
fn a_player_who_answers_the_opponents_reply_otherwise_has_left_the_lines() {
    let trainer = trainer_with_whole_lines();
    let italian = Some("italian-game".to_owned());
    for moves in ["e4 e5 Nf3 Qe7 h3 d6", "e4 e5 Nf3 d5 Nc3 d4"] {
        assert_eq!(id(&trainer, white(moves)), italian, "{moves}");
        assert_eq!(left(&trainer, white(moves)), (1, 0), "{moves}");
    }
    assert_eq!(left(&trainer, white("e4 e5 Nf3 Qe7")), (0, 0), "ended");
    // Several Openings have the last move that is in any Lines.
    for moves in ["d4 e6 h3 d5", "e4 e5 Nf3 Nc6 h3 Nf6"] {
        assert_eq!(id(&trainer, white(moves)), None, "{moves}");
    }
}

#[test]
fn another_order_of_moves_to_the_same_position_is_no_deviation() {
    let file = opening("white", &[("a", "d4 d5 Nf3 Nf6 Bf4 e6 e3")]);
    let trainer = trainer_with(&[&file]).unwrap();
    assert_eq!(left(&trainer, white("d4 d5 Bf4 Nf6 Nf3 e6 e3")), (0, 0));
    assert_eq!(left(&trainer, white("d4 d5 Bf4 Nf6 Nf3 e6 c4")), (1, 0));
    assert_eq!(left(&trainer, white("d4 d5 Nf3 e6 Bf4 Nf6 e3")), (0, 0));
}

#[test]
fn castling_and_check_signs_are_read() {
    let file = opening("white", &[("a", "e4 e5 Nf3 Nc6 Bb5 Nf6 O-O Nxe4 Re1")]);
    let mut trainer = trainer_with(&[&file]).unwrap();
    trainer.set_amount(Amount::Everything).unwrap();
    assert_eq!(
        left(&trainer, white("e4 e5 Nf3 Nc6 Bb5 Nf6 O-O Nxe4 Re1")),
        (0, 0)
    );
    let checks = opening("white", &[("a", "e4 f5 Qh5+")]);
    let trainer = trainer_with(&[&checks]).unwrap();
    assert_eq!(left(&trainer, white("e4 f5 Qh5+ g6")), (0, 0));
    assert_eq!(left(&trainer, white("e4 f5 Qh5 g6")), (0, 0));
}

#[test]
fn a_game_that_cannot_be_read_does_not_stop_the_others() {
    let trainer = trainer();
    let report = report(
        &trainer,
        &[
            (1, white("e4 e5 Ke3")),
            (1, white("e4 nonsense")),
            (1, white("")),
            (1, white("e4")),
            (1, white("e4 c5 Nf3 d6")),
        ],
    );
    assert_eq!(report.games, 1);
}

#[test]
fn openings_the_app_lacks_go_by_their_main_name() {
    let trainer = trainer();
    let alekhine = |name| game(Side::Black, "e4 Nf6 e5 Nd5", name);
    let gambit = |name| game(Side::White, "e4 e5 d4 exd4", name);
    let kadas = game(Side::Black, "h4 d5 h5 Nf6", "Kádas Opening");
    let report = report(
        &trainer,
        &[
            (2, alekhine("Alekhine Defense: Normal Variation")),
            (1, alekhine("Alekhine Defense")),
            (1, gambit("Danish Gambit Accepted: Copenhagen Defense")),
            (1, gambit("Danish Gambit Declined")),
            (1, kadas),
        ],
    );
    let openings: Vec<_> = report
        .openings
        .iter()
        .map(|o| (o.name.as_str(), o.side, o.group, o.games))
        .collect();
    assert_eq!(
        openings,
        [
            ("Alekhine Defense", Side::Black, RegisterGroup::BlackVsE4, 3),
            ("Danish Gambit", Side::White, RegisterGroup::White, 2),
            ("Kádas Opening", Side::Black, RegisterGroup::BlackVsOther, 1),
        ]
    );
}

/// The game does not reach the app's Lines, but the site knows the opening.
#[test]
fn an_opening_the_app_has_for_the_other_side_is_not_called_missing() {
    let trainer = trainer();
    let taught_for = |game| {
        let opening = only(&trainer, game);
        (opening.id, opening.taught_for)
    };
    let pirc = "Pirc Defense";
    assert_eq!(
        taught_for(game(Side::White, "d4 d6 f3 Nf6 e4", pirc)),
        (None, Some(Side::Black))
    );
    let gambit = "Queen's Gambit Declined";
    assert_eq!(
        taught_for(game(Side::Black, "d4 e6 c4 b6", gambit)),
        (None, Some(Side::White))
    );
    let alekhine = game(Side::Black, "e4 Nf6 e5 Nd5", "Alekhine Defense");
    assert_eq!(taught_for(alekhine), (None, None));

    let focus = report(
        &trainer,
        &[(20, game(Side::White, "d4 d6 f3 Nf6 e4", pirc))],
    )
    .focus;
    assert!(matches!(
        focus[..],
        [Focus::Missing {
            taught_for: Some(Side::Black),
            ..
        }]
    ));
}

#[test]
fn an_opening_the_app_has_is_listed_once_also_when_its_lines_are_not_reached() {
    let mut trainer = trainer();
    learn(&mut trainer, "italian-philidor");
    let early = game(Side::White, "Nf3 Nc6 e4 Nf6 Bc4 e5", "Italian Game");
    let in_lines = white("e4 e5 Nf3 Nc6 Bc4 Bc5 b4");
    let both = report(&trainer, &[(2, early), (1, in_lines)]).openings;
    assert_eq!(both.len(), 1);
    assert_eq!(both[0].id.as_deref(), Some("italian-game"));
    assert_eq!((both[0].games, both[0].left_by_player), (3, 1));

    let report = report(&trainer, &[(20, early)]);
    assert!(report.less_important.is_empty(), "it does occur");
    assert!(report.focus.is_empty(), "nobody has left its lines");

    let french = game(Side::Black, "d4 e6 e4 d5", "French Defense");
    assert_eq!(only(&trainer, french).group, RegisterGroup::BlackVsE4);
}

#[test]
fn a_game_without_a_name_counts_but_is_not_listed() {
    let unnamed = Game {
        opening: None,
        ..black("a3 a6")
    };
    let report = report(&trainer(), &[(1, unnamed)]);
    assert_eq!(report.games, 1);
    assert!(report.openings.is_empty());
}

#[test]
fn results_are_always_shown_but_the_score_only_from_20_games() {
    let trainer = trainer();
    let alekhine = |result| Game {
        result,
        ..black("e4 Nf6 e5 Nd5")
    };
    let report_of = |lost| {
        let games = [
            (9, alekhine(GameResult::Won)),
            (4, alekhine(GameResult::Drawn)),
            (lost, alekhine(GameResult::Lost)),
        ];
        let opening = report(&trainer, &games).openings.remove(0);
        let Results { won, drawn, lost } = opening.results;
        ((won, drawn, lost), opening.score_percent)
    };
    assert_eq!(report_of(6), ((9, 4, 6), None));
    assert_eq!(report_of(7), ((9, 4, 7), Some(55)), "a draw is half a win");
}

/// Games in an Opening, some of which the player leaves at move 3.
fn italian(followed: usize, left: usize) -> [(usize, Game<'static>); 2] {
    [
        (followed, white("e4 e5 Nf3 Nc6 Bc4 Bc5 c3 Nf6 d3")),
        (left, white("e4 e5 Nf3 Nc6 Bc4 Bc5 b4 Bxb4 c3")),
    ]
}

/// Games that give no advice of their own.
fn others(times: usize) -> (usize, Game<'static>) {
    let unnamed = Game {
        opening: None,
        ..black("a3 a6")
    };
    (times, unnamed)
}

#[test]
fn an_opening_the_player_often_leaves_is_worth_focus() {
    let trainer = trainer();
    let focus = |followed, left| {
        let [a, b] = italian(followed, left);
        report(&trainer, &[a, b, others(30)]).focus
    };
    assert_eq!(
        focus(4, 2),
        [Focus::Taught {
            id: "italian-game".into(),
            name: "Italian Game".into(),
            games: 6,
            left: 2,
            move_number: 4,
            line_to_learn: focus_line(&trainer),
        }]
    );
    assert_eq!(focus(5, 2), [], "less than a third");
    assert_eq!(focus(2, 2), [], "too few games");
    assert_eq!(focus(3, 2).len(), 1, "five are enough");
}

fn focus_line(trainer: &Trainer) -> Option<String> {
    let screen = trainer.start_screen().unwrap();
    Some(screen.line_to_learn.unwrap().line)
}

#[test]
fn an_opening_with_a_learned_line_can_be_practised() {
    let mut trainer = trainer();
    learn(&mut trainer, "italian-philidor");
    let [a, b] = italian(4, 2);
    let report = report(&trainer, &[a, b, others(30)]);
    assert!(matches!(
        &report.focus[..],
        [Focus::Taught {
            line_to_learn: None,
            ..
        }]
    ));
}

#[test]
fn an_opening_the_app_lacks_is_worth_focus_when_it_is_common() {
    let trainer = trainer();
    let focus = |times, others: usize| {
        let other = Game {
            opening: None,
            ..black("a3 a6")
        };
        let alekhine = game(Side::Black, "e4 Nf6 e5 Nd5", "Alekhine Defense");
        report(&trainer, &[(times, alekhine), (others, other)]).focus
    };
    assert_eq!(
        focus(5, 45),
        [Focus::Missing {
            name: "Alekhine Defense".into(),
            side: Side::Black,
            games: 5,
            of_games: 50,
            taught_for: None,
        }]
    );
    assert_eq!(focus(5, 46), [], "less than one in ten");
    assert_eq!(focus(4, 16), [], "too few games");
}

#[test]
fn there_is_no_advice_from_fewer_than_20_games() {
    let trainer = trainer();
    let [a, b] = italian(4, 2);
    assert!(report(&trainer, &[a, b, others(13)]).focus.is_empty());
    assert_eq!(report(&trainer, &[a, b, others(14)]).focus.len(), 1);
    assert!(report(&trainer, &[]).openings.is_empty());
}

#[test]
fn only_the_three_most_frequent_are_worth_focus() {
    let names = ["A", "B", "C", "D"];
    let games: Vec<_> = names
        .iter()
        .enumerate()
        .map(|(index, name)| (10 + index, game(Side::Black, "e4 Nf6 e5 Nd5", name)))
        .collect();
    let focus = report(&trainer(), &games).focus;
    let names: Vec<_> = focus
        .iter()
        .map(|focus| match focus {
            Focus::Missing { name, .. } | Focus::Taught { name, .. } => name.as_str(),
        })
        .collect();
    assert_eq!(names, ["D", "C", "B"]);
}

#[test]
fn a_started_opening_that_never_occurs_is_less_important() {
    let mut trainer = trainer();
    learn(&mut trainer, "italian-philidor");
    learn(&mut trainer, "caro-kann-advance");
    let sicilian = |times| (times, white("e4 c5 Nf3 d6"));
    let names = |report: GameReport| -> Vec<_> {
        let less = report.less_important.into_iter();
        less.map(|opening| opening.name).collect()
    };
    assert_eq!(
        names(report(&trainer, &[sicilian(20)])),
        ["Italian Game"],
        "nothing is known about the games as Black"
    );
    assert!(names(report(&trainer, &[sicilian(19), others(19)])).is_empty());
    let played = [sicilian(20), (1, white("e4 e5 Nf3 Nc6 Bc4 Nf6"))];
    assert!(names(report(&trainer, &played)).is_empty());
}

#[test]
fn counts_from_several_accounts_are_added_together() {
    let trainer = trainer();
    let mut counts = GameCounts::default();
    for _ in 0..2 {
        counts.add(&trainer.count_games([white("e4 c5 Nf3 d6"), black("e4 c6 d4 d5")]));
    }
    let report = trainer.game_report(&counts).unwrap();
    assert_eq!(report.games, 4);
    assert!(report.openings.iter().all(|opening| opening.games == 2));
}

#[test]
fn a_game_is_named_after_its_last_position_with_a_name() {
    for (moves, name) in [
        ("e4 e5 Nf3 Nc6 Bc4 h6 a3 a6 Nxe5", Some("Italian Game")),
        ("e4 Nf6 e5 Nd5", Some("Alekhine Defense")),
        // Another order of moves.
        (
            "Nf3 Nf6 d4 g6 c4 Bg7 Nc3 d6 e4",
            Some("King's Indian Defense"),
        ),
        ("e4 nonsense", Some("King's Pawn Game")),
        ("", None),
    ] {
        assert_eq!(opening_name(moves), name, "{moves}");
    }
}
