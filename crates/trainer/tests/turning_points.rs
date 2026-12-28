//! Turning Points in the player's own games, with a scripted judge in place of
//! the Engine.

use cozy_chess::{Board, util};
use trainer::{
    Care, ExerciseKind, Gain, Game, GameResult, Judge, JudgedLine, Score, Side, Stopped,
    TurningPoint, turning_points,
};

/// What the judge says about the position after so many moves of the game.
type Said = (usize, Care, Vec<JudgedLine>);

fn lines(lines: &[(Score, &str)]) -> Vec<JudgedLine> {
    let line = |&(score, moves): &(Score, &str)| JudgedLine {
        score,
        moves: moves.split(' ').map(str::to_owned).collect(),
    };
    lines.iter().map(line).collect()
}

fn quick(moves: usize, score: Score, best: &str) -> Said {
    (moves, Care::Quick, lines(&[(score, best)]))
}

fn careful(moves: usize, best: &[(Score, &str)]) -> Said {
    (moves, Care::Careful, lines(best))
}

/// Answers from a table. Without an answer, a quick judgement is that the game
/// is even and that the move played is the best, and a careful one fails the
/// test.
struct Scripted {
    /// The positions of the game, each with the move played in it, or any
    /// legal move after the last one.
    positions: Vec<(String, Option<String>)>,
    said: Vec<Said>,
    asked: Vec<(usize, Care)>,
}

impl Scripted {
    fn new(moves: &str, said: Vec<Said>) -> Self {
        let mut board = Board::default();
        let mut positions = vec![];
        let mut moves = moves.split_whitespace();
        loop {
            let played = moves.next();
            let played = played.and_then(|san| util::parse_san_move(&board, san).ok());
            let mut any = None;
            board.generate_moves(|moves| {
                any = moves.into_iter().next();
                true
            });
            let best = played.or(any);
            let best = best.map(|best| util::display_uci_move(&board, best).to_string());
            positions.push((board.to_string(), best));
            match played {
                Some(played) => board.play(played),
                None => break,
            }
        }
        Self {
            positions,
            said,
            asked: vec![],
        }
    }
}

impl Judge for Scripted {
    fn judge(&mut self, position: &str, care: Care) -> Result<Vec<JudgedLine>, Stopped> {
        let mut positions = self.positions.iter();
        let moves = positions.position(|(fen, _)| fen == position).unwrap();
        self.asked.push((moves, care));
        let mut said = self.said.iter();
        if let Some((_, _, lines)) = said.find(|said| (said.0, said.1) == (moves, care)) {
            return Ok(lines.clone());
        }
        assert_eq!(care, Care::Quick, "after {moves} moves");
        let best = self.positions[moves].1.as_ref();
        let best = best.expect("a position where the game has ended is not judged");
        Ok(lines(&[(Score::Pawns(0), best)]))
    }
}

/// The Turning Points, and what the judge was asked.
fn found(side: Side, moves: &str, said: Vec<Said>) -> (Vec<TurningPoint>, Vec<(usize, Care)>) {
    let mut judge = Scripted::new(moves, said);
    let points = turning_points(&game(side, moves), &mut judge).unwrap();
    (points, judge.asked)
}

fn game(side: Side, moves: &str) -> Game<'_> {
    Game {
        side,
        moves,
        opening: None,
        result: GameResult::Lost,
        played_on: None,
    }
}

/// Black defends f7 badly, and White mates there.
const SCHOLARS_MATE: &str = "e4 e5 Bc4 Nc6 Qh5 Nf6 Qxf7#";

/// What the judge says about it: g6 was the move.
fn mate_allowed() -> Vec<Said> {
    vec![
        quick(5, Score::Pawns(-30), "g7g6"),
        quick(6, Score::Mate(1), "h5f7"),
        careful(
            5,
            &[
                (Score::Pawns(-30), "g7g6 h5f3 g8f6"),
                (Score::Pawns(-80), "d8e7 g1f3 g8f6"),
            ],
        ),
        careful(6, &[(Score::Mate(1), "h5f7"), (Score::Pawns(40), "h5f3")]),
    ]
}

/// Black puts the queen where a knight takes it, and White develops instead.
const QUEEN_LEFT: &str = "e4 e5 Nf3 Qh4 Nc3";

fn queen_left(best: (Score, &str), second: Score, answer: Score) -> Vec<Said> {
    vec![
        quick(4, best.0, "f3h4"),
        careful(4, &[best, (second, "b1c3 h4e7")]),
        careful(5, &[(answer, "h4e7 d2d4"), (Score::Pawns(-300), "h4h5")]),
    ]
}

fn queen_not_taken() -> Vec<Said> {
    let best = (Score::Pawns(800), "f3h4 b8c6 b1c3");
    queen_left(best, Score::Pawns(20), Score::Pawns(-20))
}

#[test]
fn the_chance_of_winning_follows_the_score() {
    assert_eq!(Score::Pawns(0).chance(), 50.0);
    assert_eq!(Score::Pawns(100).chance().round(), 59.0);
    assert_eq!(Score::Pawns(-100).chance().round(), 41.0);
    // Ten pawns are as good as any number.
    assert_eq!(Score::Pawns(1000).chance().round(), 98.0);
    assert_eq!(Score::Pawns(1000).chance(), Score::Pawns(9999).chance());
    assert_eq!(
        Score::Pawns(-1000).chance(),
        Score::Pawns(i32::MIN).chance()
    );
    assert_eq!(Score::Mate(7).chance(), 100.0);
    assert_eq!(Score::Mate(-1).chance(), 0.0);
}

#[test]
fn the_engine_is_told_how_much_to_work() {
    assert_eq!((Care::Quick.nodes(), Care::Quick.lines()), (150_000, 1));
    assert_eq!(
        (Care::Careful.nodes(), Care::Careful.lines()),
        (1_500_000, 2)
    );
}

#[test]
fn a_move_that_allows_mate_cost_something_and_the_mate_is_to_find() {
    let (points, asked) = found(Side::Black, SCHOLARS_MATE, mate_allowed());
    let expected = TurningPoint {
        move_number: 3,
        start: "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 2 3".into(),
        opponent_move: Some("d1h5".into()),
        played: "g8f6".into(),
        best_line: vec!["g7g6".into(), "h5f3".into(), "g8f6".into()],
        answer_line: vec!["h5f7".into()],
        chance_before: 47,
        chance_after: 0,
        missed: false,
        gain: Some(Gain::MateInOne),
        exercise: Some(ExerciseKind::Answer),
    };
    assert_eq!(points, [expected]);
    // Every position once, but not the mate. Then the one that looked like a
    // Turning Point, before and after the move.
    let mut expected: Vec<_> = (0..7).map(|moves| (moves, Care::Quick)).collect();
    expected.extend([(5, Care::Careful), (6, Care::Careful)]);
    assert_eq!(asked, expected);
}

#[test]
fn a_piece_the_opponent_left_is_a_chance_missed() {
    let (points, _) = found(Side::White, QUEEN_LEFT, queen_not_taken());
    let expected = TurningPoint {
        move_number: 3,
        start: "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R b KQkq - 1 2".into(),
        opponent_move: Some("d8h4".into()),
        played: "b1c3".into(),
        best_line: vec!["f3h4".into(), "b8c6".into(), "b1c3".into()],
        answer_line: vec!["h4e7".into(), "d2d4".into()],
        chance_before: 95,
        chance_after: 52,
        // White is as well off as before the queen was left.
        missed: true,
        gain: Some(Gain::Piece),
        exercise: Some(ExerciseKind::Better),
    };
    assert_eq!(points, [expected]);
}

#[test]
fn a_chance_is_missed_only_if_the_opponent_gave_it() {
    // White was winning already before the queen was left.
    let mut said = queen_not_taken();
    said.push(quick(3, Score::Pawns(-800), "d8h4"));
    let (points, _) = found(Side::White, QUEEN_LEFT, said);
    assert!(!points[0].missed);
    // Then what was there is looked for in the opponent's answer.
    assert_eq!(points[0].gain, None);

    // The line goes 5 points under the chance White had before it.
    assert!(Score::Pawns(54).chance() - 50.0 < 5.0);
    assert!(Score::Pawns(55).chance() - 50.0 > 5.0);
    for (for_black, is_missed) in [(-54, true), (-55, false)] {
        let best = (Score::Pawns(800), "f3h4 b8c6 b1c3");
        let mut said = queen_left(best, Score::Pawns(20), Score::Pawns(0));
        said.push(quick(3, Score::Pawns(for_black), "d8h4"));
        let (points, _) = found(Side::White, QUEEN_LEFT, said);
        assert_eq!(points[0].missed, is_missed, "{for_black}");
    }

    // The first move of the game has nothing before it.
    let said = vec![
        quick(0, Score::Pawns(30), "e2e4"),
        quick(1, Score::Pawns(200), "e7e5"),
        careful(0, &[(Score::Pawns(30), "e2e4")]),
        careful(1, &[(Score::Pawns(200), "e7e5")]),
    ];
    let (points, _) = found(Side::White, "g4", said);
    assert_eq!(points.len(), 1);
    assert_eq!((points[0].move_number, points[0].missed), (1, false));
    assert_eq!(points[0].opponent_move, None);
    assert_eq!(points[0].start, Board::default().to_string());
}

#[test]
fn the_chance_must_fall_by_15_points() {
    // After White's move the game is even.
    assert!(Score::Pawns(168).chance() - 50.0 < 15.0);
    assert!(Score::Pawns(169).chance() - 50.0 > 15.0);
    for (before, is_one) in [(168, false), (169, true)] {
        let best = (Score::Pawns(before), "f3h4 b8c6 b1c3");
        let said = queen_left(best, Score::Pawns(0), Score::Pawns(0));
        let (points, asked) = found(Side::White, QUEEN_LEFT, said);
        assert_eq!(points.len(), usize::from(is_one), "{before}");
        assert_eq!(asked[6..], [(4, Care::Careful), (5, Care::Careful)]);
    }
}

#[test]
fn a_careful_judgement_follows_a_quick_one_within_5_points_of_the_line() {
    assert!(Score::Pawns(110).chance() - 50.0 < 10.0);
    assert!(Score::Pawns(111).chance() - 50.0 > 10.0);
    for (before, is_careful) in [(110, false), (111, true)] {
        let best = (Score::Pawns(before), "f3h4");
        let said = queen_left(best, Score::Pawns(0), Score::Pawns(0));
        let (points, asked) = found(Side::White, QUEEN_LEFT, said);
        assert_eq!(points, []);
        assert_eq!(asked.len(), if is_careful { 8 } else { 6 }, "{before}");
    }
}

#[test]
fn the_best_move_is_never_a_turning_point() {
    // The quick judgement prefers the move played, however bad it looks.
    let mut said = mate_allowed();
    said[0] = quick(5, Score::Pawns(-30), "g8f6");
    let (points, asked) = found(Side::Black, SCHOLARS_MATE, said);
    assert_eq!(points, []);
    assert!(asked.iter().all(|&(_, care)| care == Care::Quick));

    // The careful one does, so the position after it is not judged again.
    let mut said = mate_allowed();
    said[2] = careful(5, &[(Score::Mate(-1), "g8f6 h5f7")]);
    let (points, asked) = found(Side::Black, SCHOLARS_MATE, said);
    assert_eq!(points, []);
    assert_eq!(asked[7..], [(5, Care::Careful)]);
}

#[test]
fn only_the_players_moves_are_turning_points() {
    // The same game from the other side: Black's move is not White's to answer for.
    let (points, asked) = found(Side::White, SCHOLARS_MATE, mate_allowed());
    assert_eq!(points, []);
    assert_eq!(asked.len(), 7);
}

/// White's knight takes on c7 with check, and then the rook in the corner.
const KNIGHT_FORK: &str = "e4 e5 Nc3 Qh4 Nd5 Nf6 Nxc7+ Kd8 Nxa8";

fn fork_allowed(answer: &str, other: Score) -> Vec<Said> {
    vec![
        quick(5, Score::Pawns(-50), "f8d6"),
        quick(6, Score::Pawns(500), "d5c7"),
        careful(
            5,
            &[
                (Score::Pawns(-50), "f8d6 g1f3"),
                (Score::Pawns(-60), "e8d8 g1f3"),
            ],
        ),
        careful(6, &[(Score::Pawns(500), answer), (other, "d5f6 g7f6")]),
    ]
}

#[test]
fn a_tactic_in_the_line_is_named() {
    let said = fork_allowed("d5c7 e8d8 c7a8", Score::Pawns(0));
    let (points, _) = found(Side::Black, KNIGHT_FORK, said);
    assert_eq!(points.len(), 1);
    let point = &points[0];
    assert_eq!((point.gain, point.missed), (Some(Gain::Fork), false));
    assert_eq!((point.chance_before, point.chance_after), (45, 14));
    assert_eq!(point.exercise, Some(ExerciseKind::Answer));
}

#[test]
fn nothing_is_named_when_the_rules_cannot_tell() {
    // A line that takes nothing, and one too short to show the fork.
    for answer in ["d2d4 h4e4 f1e2", "d5c7 e8d8"] {
        let said = fork_allowed(answer, Score::Pawns(0));
        let (points, _) = found(Side::Black, KNIGHT_FORK, said);
        assert_eq!(points[0].gain, None, "{answer}");
    }
    // Mate in three is too far away to name.
    for (moves, gain) in [(3, None), (2, Some(Gain::MateInTwo))] {
        let mut said = mate_allowed();
        said[3] = careful(6, &[(Score::Mate(moves), "h5f3")]);
        let (points, _) = found(Side::Black, SCHOLARS_MATE, said);
        assert_eq!(points[0].gain, gain);
    }
}

#[test]
fn a_piece_could_be_taken_if_its_side_ends_two_pawns_ahead() {
    for (line, gain) in [
        ("d5f6", Some(Gain::Piece)),
        // The knight is taken back.
        ("d5f6 g7f6 d1h5", None),
        // A pawn alone is too little.
        ("d5c7 e8d8", None),
    ] {
        let said = fork_allowed(line, Score::Pawns(0));
        let (points, _) = found(Side::Black, KNIGHT_FORK, said);
        assert_eq!(points[0].gain, gain, "{line}");
    }
}

#[test]
fn it_is_an_exercise_when_one_move_is_more_than_35_points_ahead() {
    assert!(100.0 - Score::Pawns(168).chance() > 35.0);
    assert!(100.0 - Score::Pawns(169).chance() < 35.0);
    // A chance missed: the best move, if it is clear.
    for (second, exercise) in [(168, Some(ExerciseKind::Better)), (169, None)] {
        let best = (Score::Mate(3), "f3h4 b8c6 b1c3");
        let said = queen_left(best, Score::Pawns(second), Score::Pawns(0));
        let (points, _) = found(Side::White, QUEEN_LEFT, said);
        assert_eq!(points[0].exercise, exercise, "{second}");
    }
    // A move that cost: the opponent's answer if it is clear, and otherwise
    // the player's best move if that is.
    for (other_answer, other_move, exercise) in [
        (0, -60, Some(ExerciseKind::Answer)),
        (0, -900, Some(ExerciseKind::Answer)),
        (400, -900, Some(ExerciseKind::Better)),
        (400, -60, None),
    ] {
        let mut said = fork_allowed("d5c7 e8d8 c7a8", Score::Pawns(other_answer));
        said[2] = careful(
            5,
            &[
                (Score::Pawns(-50), "f8d6 g1f3"),
                (Score::Pawns(other_move), "e8d8 g1f3"),
            ],
        );
        let (points, _) = found(Side::Black, KNIGHT_FORK, said);
        assert_eq!(points[0].exercise, exercise, "{other_answer} {other_move}");
    }
    // With one legal move there is nothing to find.
    let mut said = mate_allowed();
    said[3] = careful(6, &[(Score::Mate(1), "h5f7")]);
    let (points, _) = found(Side::Black, SCHOLARS_MATE, said);
    assert_eq!(points[0].exercise, None);
}

#[test]
fn a_mate_by_the_player_is_won_without_asking() {
    // The judge prefers another move, but the game is over.
    let said = vec![quick(3, Score::Pawns(0), "d7d5")];
    let (points, asked) = found(Side::Black, "f3 e5 g4 Qh4#", said);
    assert_eq!(points, []);
    assert_eq!(asked.len(), 4);
}

#[test]
fn a_move_that_stalemates_leaves_an_even_game() {
    let moves = "c4 h5 h4 a5 Qa4 Ra6 Qxa5 Rah6 Qxc7 f6 Qxd7+ Kf7 Qxb7 Qd3 Qxb8 Qh7 Qxc8 Kg6 Qe6";
    let said = vec![
        quick(17, Score::Pawns(-900), "f7g6"),
        quick(18, Score::Pawns(900), "c8c5"),
        careful(
            18,
            &[(Score::Pawns(900), "c8c5"), (Score::Pawns(-900), "c8b8")],
        ),
    ];
    let (points, asked) = found(Side::White, moves, said);
    assert_eq!(points.len(), 1);
    let point = &points[0];
    assert_eq!((point.move_number, point.played.as_str()), (10, "c8e6"));
    assert_eq!((point.chance_before, point.chance_after), (96, 50));
    assert_eq!((point.missed, point.gain), (false, None));
    assert_eq!(point.answer_line, [""; 0]);
    // There is no answer to find, so the better move is.
    assert_eq!(point.exercise, Some(ExerciseKind::Better));
    assert_eq!(asked.len(), 19 + 1);
}

#[test]
fn a_move_that_cannot_be_read_ends_the_game_quietly() {
    let (points, asked) = found(Side::White, "e4 e5 Zz9 Nf6 Qh5", vec![]);
    assert_eq!(points, []);
    assert_eq!(asked.len(), 3);
}

/// Says the same about every position.
struct Says(Result<Vec<JudgedLine>, Stopped>);

impl Judge for Says {
    fn judge(&mut self, _: &str, _: Care) -> Result<Vec<JudgedLine>, Stopped> {
        self.0.clone()
    }
}

#[test]
fn a_run_stops_when_the_judge_does_or_makes_no_sense() {
    let game = game(Side::White, "e4 e5");
    for says in [
        Err(Stopped),
        Ok(vec![]),
        // Not legal, and not a move.
        Ok(lines(&[(Score::Pawns(0), "e2e5")])),
        Ok(lines(&[(Score::Pawns(0), "best")])),
    ] {
        assert_eq!(turning_points(&game, &mut Says(says)), Err(Stopped));
    }
}

#[test]
fn a_line_is_kept_as_far_as_it_is_legal() {
    let mut said = mate_allowed();
    said[2] = careful(5, &[(Score::Pawns(-30), "g7g6 h5f7 g8f6")]);
    let (points, _) = found(Side::Black, SCHOLARS_MATE, said);
    // The pawn is in the way of the queen now.
    assert_eq!(points[0].best_line, ["g7g6"]);
}
