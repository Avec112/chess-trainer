//! Turning Points in the player's own games, with a scripted judge in place of
//! the Engine.

mod common;

use std::path::Path;

use common::{Calendar, trainer};
use cozy_chess::{Board, util};
use jiff::{Timestamp, ToSpan};
use trainer::{
    Account, Advice, Care, Content, ExerciseFile, ExerciseKind, ExerciseView, Explored, Gain, Game,
    GameResult, Judge, JudgedLine, Judging, Level, Motif, MotifSummary, MoveOutcome, Outlook,
    Score, Side, Site, Speed, Stopped, Trainer, Turn, TurningPoint, Unjudged, Verdict,
    turning_points,
};

const OWN: Motif = Motif::YourGames;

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
    /// How far the judge was told the game had come, each time.
    steps: Vec<(usize, usize)>,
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
            steps: vec![],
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

    fn reached(&mut self, step: usize, steps: usize) {
        self.steps.push((step, steps));
    }
}

/// How far the judge was told a game had come, each time.
fn steps(side: Side, moves: &str, said: Vec<Said>) -> Vec<(usize, usize)> {
    let mut judge = Scripted::new(moves, said);
    turning_points(&game(side, moves), &mut judge).unwrap();
    judge.steps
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

fn cost() -> Vec<TurningPoint> {
    found(Side::Black, SCHOLARS_MATE, mate_allowed()).0
}

fn missed() -> Vec<TurningPoint> {
    found(Side::White, QUEEN_LEFT, queen_not_taken()).0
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
    assert_eq!((Care::Shallow.nodes(), Care::Shallow.lines()), (50_000, 10));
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
        // Both for Black: a little behind, and then mated in one.
        score_before: Some(Score::Pawns(-30)),
        score_after: Some(Score::Mate(-1)),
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
        // The judge gave Black 20 less than even after the move.
        score_before: Some(Score::Pawns(800)),
        score_after: Some(Score::Pawns(20)),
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
                (Score::Pawns(-50), "f8d6 g1f3 g8e7"),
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
        ("d5f6 e8d8", Some(Gain::Piece)),
        // The line ends before the knight can be taken back.
        ("d5f6", None),
        // It ends by taking a pawn, which the rook may take back.
        ("d5f6 e8d8 f6h7", None),
        // The knight is taken back.
        ("d5f6 g7f6 d1h5", None),
        // A pawn alone is too little.
        ("d5c7 e8d8", None),
        // The knight is lost, but the answer does not take it.
        ("d2d3 f8d6 d5f6 e8d8", None),
    ] {
        let said = fork_allowed(line, Score::Pawns(0));
        let (points, _) = found(Side::Black, KNIGHT_FORK, said);
        assert_eq!(points[0].gain, gain, "{line}");
    }
    // A chance missed: one pawn, two, and a queen that the best move does not take.
    for (best, gain) in [
        ("f3e5 d7d6 e5f3", None),
        ("f3e5 d7d6 e5f7 b8c6", Some(Gain::Piece)),
        ("d2d3 b8c6 f3h4 c6d4", None),
    ] {
        let best = (Score::Pawns(800), best);
        let said = queen_left(best, Score::Pawns(20), Score::Pawns(-20));
        let (points, _) = found(Side::White, QUEEN_LEFT, said);
        assert_eq!(points[0].gain, gain, "{}", best.1);
    }
}

#[test]
fn a_pawn_that_is_taken_back_is_no_chance_though_the_move_played_loses_two() {
    let best = (Score::Pawns(800), "f3e5 h4e4 f1e2");
    let mut said = queen_left(best, Score::Pawns(20), Score::Pawns(-20));
    said[2] = careful(5, &[(Score::Pawns(-20), "h4e4 d1e2 e4c2 d2d3")]);
    let (points, _) = found(Side::White, QUEEN_LEFT, said);
    assert_eq!((points[0].missed, points[0].gain), (true, None));
}

/// What is named at the last move of a game, when the judge says that `best`
/// was the line to play there, and that `answer` follows the move played.
fn named(moves: &str, best: &str, answer: &str, missed: bool) -> Option<Gain> {
    let last = moves.split_whitespace().count() - 1;
    let side = if last.is_multiple_of(2) {
        Side::White
    } else {
        Side::Black
    };
    // For the side to move: the player before the move, the opponent after it.
    let (before, after) = if missed { (300, 0) } else { (0, 300) };
    let said = vec![
        quick(last, Score::Pawns(before), best),
        quick(last + 1, Score::Pawns(after), answer),
        careful(last, &[(Score::Pawns(before), best)]),
        careful(last + 1, &[(Score::Pawns(after), answer)]),
    ];
    let (points, _) = found(side, moves, said);
    assert_eq!(points.len(), 1, "{moves}");
    let point = &points[0];
    assert_eq!(point.missed, missed, "{moves}");
    // Every move of the lines is legal.
    let lines = (point.best_line.join(" "), point.answer_line.join(" "));
    assert_eq!(lines, (best.to_owned(), answer.to_owned()));
    point.gain
}

// Real games, with the lines Stockfish gave. Three moves counted from the
// position named the exchanges in them, and not the queen.

/// White has just taken a rook on d4, and Black takes back with the bishop.
const ROOK_TAKEN: &str = "e4 c5 Nf3 Nc6 b4 b6 b5 Nd4 Bb2 Nxf3+ Qxf3 Bb7 Bc4 e6 O-O Nf6 Re1 Be7 \
    d3 O-O Nd2 d5 exd5 Bxd5 Ne4 Bxc4 dxc4 Nxe4 Qxe4 Bf6 Rad1 Qe7 Bc1 Rad8 a4 Rd4 Rxd4 Bxd4";

/// White lets the bishops and the queens be traded on e2.
const TRADES_ON_E2: &str = "e4 d5 exd5 Qxd5 Nf3 Bg4 Be2 Nf6 O-O e6 Nc3 Qh5 d4 Bd6 Ne5";

/// Black's bishop on c2 can win a rook for itself, and Black plays f5.
const ROOK_FOR_BISHOP: &str = "e4 c5 Nf3 Nc6 d4 cxd4 Nxd4 Nxd4 Qxd4 d6 e5 Qa5+ Nc3 dxe5 Bb5+ Qxb5 \
    Nxb5 exd4 Nc7+ Kd8 Nxa8 Bf5 Bf4 f6 Bc7+ Kc8 O-O Bxc2 Rac1 d3 Ba5 e5 Nc7 b6 Ne6 Ne7 Nxf8 Rxf8 \
    Bb4 Re8 Rfd1 e4 f3 f5";

/// Black can win the queen by giving a rook for the bishop on g2, and plays Qf6.
const QUEEN_TO_WIN: &str = "f4 Nc6 Nf3 b6 g3 Bb7 Bg2 e6 O-O Bc5+ e3 Nf6 h3 Ne4 Kh2 g5 d3 Nxg3 \
    Kxg3 gxf4+ exf4 Rg8+ Kh2 Nd4 c3 Nf5 d4 Bd6 Rg1 Nh4 Qe2 Qf6";

/// Black leaves the knight on e5 to the pawn on f4.
const KNIGHT_LEFT: &str = "e4 c5 Nf3 Nc6 d3 d6 c3 Nf6 g3 g6 Bg2 Bg7 O-O O-O Nbd2 b5 Re1 b4 Nf1 \
    bxc3 bxc3 Bg4 Bd2 Qd7 h4 Bh3 Ne3 Bxg2 Kxg2 Rab8 Qc2 Ng4 Rab1 Nge5 Rb3 Na5 Rb2 Nac6 Reb1 Rxb2 \
    Rxb2 Rb8 Nxe5 Bxe5 d4 Rxb2 Qxb2 cxd4 Nc4 dxc3 Bxc3 Bxc3 Qxc3 Qb7 f3 f6 Ne3 Ne5 Nd5 Kf7 f4 Qc6";

#[test]
fn an_exchange_is_not_a_piece_that_could_be_taken() {
    // The better move takes the rook back too.
    let gain = named(ROOK_TAKEN, "c5d4 e4d3 f8c8", "g2g3 f8d8", true);
    assert_eq!(gain, None);
    // Two moves each, and nothing is left on e2.
    let answer = "g4e2 d1e2 h5e2 c3e2 c7c5";
    assert_eq!(named(TRADES_ON_E2, "h2h3 g4f5 c3b5", answer, false), None);
    // The answer trades pawns and then pieces. It is the better move that gains.
    let (best, answer) = ("e7c6 b4c3 c2d1 c1d1 f6f5", "f3e4 f5e4 b4e7 e8e7 d1d2");
    assert_eq!(named(ROOK_FOR_BISHOP, best, answer, false), None);
    // A bishop for a bishop. The better move wins a pawn.
    let traded = format!("{QUEEN_TO_WIN} Nxh4 Bxf4+ Bxf4 Qxf4+ Kh1 Bxg2+");
    let gain = named(&traded, "g8g3 d4d5 b7d5 g1d1", "h4g2 f4h6 e2e3", false);
    assert_eq!(gain, None);
}

#[test]
fn a_piece_is_named_when_it_is_gone_once_the_taking_is_over() {
    // The knight is lost, and then each side takes a pawn.
    let answer = "f4e5 c6a4 e5d6 a4e4 c3f3";
    let gain = named(KNIGHT_LEFT, "e5g4 c3c4 h7h5", answer, false);
    assert_eq!(gain, Some(Gain::Piece));
    // After three moves Black has only a pawn more. The queen falls on the fifth.
    let (best, answer) = ("g8g2 g1g2 h4f3 e2f3 b7f3 g2g8", "f3h4 d6f4 h2h1 g8g3");
    assert_eq!(named(QUEEN_TO_WIN, best, answer, true), Some(Gain::Piece));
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
    assert_eq!(
        (point.score_before, point.score_after),
        (Some(Score::Pawns(900)), Some(Score::Pawns(0)))
    );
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

#[test]
fn a_judge_is_told_how_far_the_game_has_come() {
    let steps = steps(Side::Black, SCHOLARS_MATE, mate_allowed());
    assert!(steps.len() > 2);
    assert!(steps.iter().all(|&(step, of)| of > 0 && step <= of));
    let pairs = steps.windows(2);
    assert!(
        pairs.clone().all(|pair| pair[0].0 <= pair[1].0),
        "never backwards"
    );
    assert!(
        pairs.clone().all(|pair| pair[0].1 == pair[1].1),
        "one total"
    );
    // Both times through the game are told, so the second is not a standstill.
    assert_eq!(steps[0].0, 0);
    assert!(steps.last().unwrap().0 > steps[0].1 / 2);
}

#[test]
fn a_game_without_moves_never_tells_a_total_of_none() {
    let steps = steps(Side::White, "", vec![]);
    assert!(steps.iter().all(|&(step, of)| of > 0 && step <= of));
}

#[test]
fn a_beginner_is_shown_only_the_turning_points_with_a_name() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"));
    let mut unnamed = missed();
    unnamed[0].gain = None;
    let found = [cost(), unnamed].concat();
    assert!(found[0].gain.is_some());

    assert_eq!(trainer.shown(&found).unwrap(), 1);
    trainer.set_level(Level::Improving).unwrap();
    assert_eq!(trainer.shown(&found).unwrap(), 2);
}

fn lichess(username: &str) -> Account {
    Account::new(Site::Lichess, username).unwrap()
}

/// A time on a day in January 2026.
fn on(day: i8) -> Timestamp {
    format!("2026-01-{day:02}T10:00:00Z").parse().unwrap()
}

/// One mate in one that ships, at Beginner.
fn open(calendar: &Calendar, database: &Path) -> Trainer {
    let content = Content {
        exercises: &[ExerciseFile {
            motif: Motif::MateInOne,
            level: Level::Beginner,
            rows: "a,7k/p5pp/8/8/8/8/4Q1PP/3R2K1 b - - 0 1,a7a6 d1d8",
        }],
        ..Content::default()
    };
    Trainer::with_content(calendar.environment(database), content).unwrap()
}

/// A Trainer with an Account, whose two games each have a Turning Point.
fn with_two_games(calendar: &Calendar, database: &Path) -> (Trainer, Account) {
    let mut trainer = open(calendar, database);
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    trainer
        .save_gone_through(&account, on(9), Speed::Blitz, &missed())
        .unwrap();
    trainer
        .save_gone_through(&account, on(12), Speed::Blitz, &cost())
        .unwrap();
    (trainer, account)
}

fn own(trainer: &Trainer) -> MotifSummary {
    let summary = trainer.exercises_screen().unwrap().motifs.pop().unwrap();
    assert_eq!(summary.motif, OWN);
    assert_eq!(summary, trainer.turning_points().unwrap().exercises);
    summary
}

/// Solves the Exercise at hand: the one that ships, or one from the two games.
fn solve(trainer: &mut Trainer, view: &ExerciseView) -> ExerciseView {
    let mut ways = [("d1", "d8"), ("f3", "h4"), ("h5", "f7")].into_iter();
    let is_legal = |from, to| {
        view.legal_moves
            .iter()
            .any(|m| m.from == from && m.to == to)
    };
    let (from, to) = ways.find(|&(from, to)| is_legal(from, to)).unwrap();
    let result = trainer.play_exercise_move(from, to, 0).unwrap();
    assert_eq!(result.outcome, MoveOutcome::Correct);
    assert_eq!(result.exercise.turn, Turn::Complete);
    result.exercise
}

/// Solves a whole session, and returns each Exercise as it was solved.
fn solve_all(trainer: &mut Trainer, first: Option<ExerciseView>) -> Vec<ExerciseView> {
    let mut solved = vec![];
    let mut next = first;
    while let Some(view) = next {
        solved.push(solve(trainer, &view));
        next = trainer.next_exercise().unwrap();
    }
    solved
}

fn count(database: &Path, table: &str) -> u32 {
    let database = rusqlite::Connection::open(database).unwrap();
    let query = format!("SELECT count(*) FROM {table}");
    database.query_row(&query, (), |row| row.get(0)).unwrap()
}

#[test]
fn turning_points_are_kept_and_shown_with_the_newest_game_first() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let (trainer, _) = with_two_games(&calendar, &database);
    let screen = trainer.turning_points().unwrap();
    assert_eq!(screen.games, 2);
    assert_eq!(screen.first_day.as_deref(), Some("2026-01-09"));
    assert_eq!(screen.last_day.as_deref(), Some("2026-01-12"));
    assert_eq!(screen.advice, []);
    let [cost, missed] = &screen.turning_points[..] else {
        panic!("one in each game");
    };

    assert_eq!((cost.day.as_str(), cost.side), ("2026-01-12", Side::Black));
    assert_eq!((cost.move_number, cost.missed), (3, false));
    assert_eq!(cost.gain, Some(Gain::MateInOne));
    assert_eq!(cost.position.last_move.as_ref().unwrap().san, "Qh5");
    assert_eq!(
        (cost.played.san.as_str(), cost.played.to.as_str()),
        ("Nf6", "f6")
    );
    assert_eq!(
        (cost.played_uci.as_str(), cost.best_uci.as_str()),
        ("g8f6", "g7g6")
    );
    // Black is to move, and can go on from there.
    let (explored, _) =
        trainer::play_on(&cost.play_on_from, std::slice::from_ref(&cost.played_uci)).unwrap();
    assert_eq!(explored.steps[0].shown, cost.played);
    assert_eq!(cost.answer.as_ref().unwrap().san, "Qxf7#");
    assert_eq!(cost.best.san, "g6");
    assert_eq!((cost.before, cost.after), (Outlook::Even, Outlook::Losing));

    assert_eq!(
        (missed.day.as_str(), missed.side),
        ("2026-01-09", Side::White)
    );
    assert_eq!((missed.missed, missed.gain), (true, Some(Gain::Piece)));
    assert_eq!(missed.position.last_move.as_ref().unwrap().san, "Qh4");
    assert_eq!(
        (missed.played.san.as_str(), missed.best.san.as_str()),
        ("Nc3", "Nxh4")
    );
    assert_eq!(missed.answer.as_ref().unwrap().san, "Qe7");
    assert_eq!(
        (missed.before, missed.after),
        (Outlook::Winning, Outlook::Even)
    );
    assert_ne!(cost.id, missed.id);

    drop(trainer);
    let trainer = open(&calendar, &database);
    assert_eq!(trainer.turning_points().unwrap(), screen);
    // The scores are kept too, in pawns and as the moves until mate.
    let scores = ["", "g8f6"].map(|moves| known(&trainer, moves).score);
    assert_eq!(scores, [Some(Score::Pawns(30)), Some(Score::Mate(1))]);
}

#[test]
fn the_words_for_a_chance_change_at_20_40_60_and_80() {
    let folder = tempfile::tempdir().unwrap();
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, &folder.path().join("progress.sqlite"));
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    let chances = [(100, 80), (79, 60), (59, 40), (39, 20), (19, 0)];
    for (minute, (chance_before, chance_after)) in (0..).zip(chances) {
        let point = TurningPoint {
            chance_before,
            chance_after,
            ..missed().remove(0)
        };
        let ended_at = on(1) + minute.minutes();
        trainer
            .save_gone_through(&account, ended_at, Speed::Blitz, &[point])
            .unwrap();
    }
    let mut shown = trainer.turning_points().unwrap().turning_points;
    shown.reverse();
    let words = [
        Outlook::Winning,
        Outlook::Better,
        Outlook::Even,
        Outlook::Worse,
        Outlook::Losing,
    ];
    for (point, word) in shown.iter().zip(words) {
        assert_eq!((point.before, point.after), (word, word));
    }
}

#[test]
fn a_game_is_stored_once_and_only_for_an_account_the_player_has() {
    let calendar = Calendar::starting_in_january();
    let (mut trainer, zoe) = with_two_games(&calendar, Path::new(":memory:"));
    let other = lichess("other");
    trainer.add_account(&other).unwrap();
    // A game without Turning Points is gone through too.
    trainer
        .save_gone_through(&other, on(20), Speed::Blitz, &[])
        .unwrap();

    // The same game again changes nothing, and neither does an unknown Account.
    trainer
        .save_gone_through(&zoe, on(12), Speed::Blitz, &cost())
        .unwrap();
    let unknown = lichess("unknown");
    trainer
        .save_gone_through(&unknown, on(25), Speed::Blitz, &cost())
        .unwrap();
    let screen = trainer.turning_points().unwrap();
    assert_eq!((screen.games, screen.turning_points.len()), (3, 2));
    assert_eq!(screen.last_day.as_deref(), Some("2026-01-20"));
}

#[test]
fn removing_the_account_removes_its_games_and_the_tries() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let (mut trainer, zoe) = with_two_games(&calendar, &database);
    let other = lichess("other");
    trainer.add_account(&other).unwrap();
    trainer
        .save_gone_through(&other, on(20), Speed::Blitz, &missed())
        .unwrap();
    let first = trainer.start_exercises(Some(OWN)).unwrap();
    assert_eq!(solve_all(&mut trainer, first).len(), 3);
    let first = trainer.start_exercises(Some(Motif::MateInOne)).unwrap();
    solve_all(&mut trainer, first);
    assert_eq!(count(&database, "exercise_try"), 4);
    trainer.start_exercises(Some(OWN)).unwrap();

    trainer.remove_account(&zoe).unwrap();
    assert_eq!(count(&database, "game_gone_through"), 1);
    assert_eq!(count(&database, "turning_point"), 1);
    assert_eq!(
        count(&database, "exercise_try"),
        2,
        "the other's, and the mate"
    );
    let screen = trainer.turning_points().unwrap();
    assert_eq!((screen.games, screen.turning_points.len()), (1, 1));
    assert_eq!(screen.first_day.as_deref(), Some("2026-01-20"));
    assert_eq!((own(&trainer).total, own(&trainer).solved), (1, 1));
    // The session may have had its Exercises.
    assert!(trainer.next_exercise().is_err());

    trainer.remove_account(&other).unwrap();
    for table in ["game_gone_through", "turning_point"] {
        assert_eq!(count(&database, table), 0);
    }
    assert_eq!(count(&database, "exercise_try"), 1);
    let summary = own(&trainer);
    assert_eq!((summary.total, summary.is_started), (0, false));
    assert_eq!(trainer.start_exercises(Some(OWN)).unwrap(), None);
    drop(trainer);
    assert_eq!(own(&open(&calendar, &database)).total, 0);
}

#[test]
fn a_new_turning_point_never_gets_the_tries_of_a_removed_one() {
    let calendar = Calendar::starting_in_january();
    let (mut trainer, zoe) = with_two_games(&calendar, Path::new(":memory:"));
    let ids = |trainer: &Trainer| {
        let shown = trainer.turning_points().unwrap().turning_points;
        shown.iter().map(|it| it.id).collect::<Vec<_>>()
    };
    let before = ids(&trainer);
    trainer.remove_account(&zoe).unwrap();
    trainer.add_account(&zoe).unwrap();
    trainer
        .save_gone_through(&zoe, on(9), Speed::Blitz, &missed())
        .unwrap();
    assert!(ids(&trainer).iter().all(|id| !before.contains(id)));
}

#[test]
fn reset_progress_keeps_the_turning_points_and_removes_the_tries() {
    let calendar = Calendar::starting_in_january();
    let (mut trainer, _) = with_two_games(&calendar, Path::new(":memory:"));
    let shown = trainer.turning_points().unwrap().turning_points;
    let first = trainer.start_exercises(Some(OWN)).unwrap();
    solve_all(&mut trainer, first);
    let summary = own(&trainer);
    assert_eq!((summary.solved, summary.is_started), (2, true));

    trainer.reset_progress().unwrap();
    assert_eq!(trainer.turning_points().unwrap().turning_points, shown);
    let summary = own(&trainer);
    assert_eq!((summary.total, summary.solved), (2, 0));
    assert!(!summary.is_started);
}

/// A Turning Point with something that was there.
fn point(gain: Option<Gain>, missed: bool) -> TurningPoint {
    TurningPoint {
        gain,
        missed,
        ..self::missed().remove(0)
    }
}

/// A Trainer with games that ended a minute apart, each with these Turning Points.
fn with_games(games: &[&[TurningPoint]]) -> Trainer {
    let mut trainer = trainer();
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    for (minute, points) in (0..).zip(games) {
        let ended_at = on(1) + minute.minutes();
        trainer
            .save_gone_through(&account, ended_at, Speed::Blitz, points)
            .unwrap();
    }
    trainer
}

fn advice(games: &[&[TurningPoint]]) -> Vec<Advice> {
    with_games(games).turning_points().unwrap().advice
}

/// Where these moves lead from the first Turning Point there is, and what is
/// left for the Engine.
fn explore(trainer: &Trainer, moves: &str) -> Option<(Explored, Option<Unjudged>)> {
    let id = trainer.turning_points().unwrap().turning_points[0].id;
    let moves: Vec<_> = moves.split_whitespace().map(str::to_owned).collect();
    trainer.explore_turning_point(id, &moves).unwrap()
}

/// Where they lead, when that needs no Engine.
fn known(trainer: &Trainer, moves: &str) -> Explored {
    let (explored, unjudged) = explore(trainer, moves).unwrap();
    assert_eq!(unjudged, None, "{moves}");
    assert_eq!(explored.judging, Judging::Stored, "{moves}");
    explored
}

/// Where they lead, when the Engine must judge it: what there is without it,
/// and what waits for it.
fn unjudged(trainer: &Trainer, moves: &str) -> (Explored, Unjudged) {
    let (explored, unjudged) = explore(trainer, moves).unwrap();
    assert_eq!((explored.white, &explored.next), (None, &None), "{moves}");
    assert_eq!(explored.score, None, "{moves}");
    assert_eq!(explored.judging, Judging::NoEngine, "{moves}");
    assert!(!explored.ended, "{moves}");
    (explored, unjudged.expect(moves))
}

/// The Engine's move, in standard notation and as it is written to try it.
fn next(explored: &Explored) -> Option<(&str, &str)> {
    let next = explored.next.as_ref()?;
    Some((next.shown.san.as_str(), next.uci.as_str()))
}

#[test]
fn before_a_move_is_tried_the_stored_judgement_and_best_move_are_shown() {
    let trainer = with_games(&[&cost()]);
    let before = trainer.turning_points().unwrap();
    let explored = known(&trainer, "");
    assert_eq!(explored.steps, []);
    assert_eq!((explored.turn, explored.ended), (Side::Black, false));
    // Black had 47 with the best move, so White has the rest.
    assert_eq!(explored.white, Some(53));
    // Black was 0.3 pawns behind, so White is as far ahead.
    assert_eq!(explored.score, Some(Score::Pawns(30)));
    assert_eq!(next(&explored), Some(("g6", "g7g6")));
    assert_eq!(explored.verdict, None);
    let is_legal = |from, to| {
        let mut legal = explored.legal_moves.iter();
        legal.any(|legal| (legal.from.as_str(), legal.to.as_str()) == (from, to))
    };
    assert!(is_legal("g8", "f6") && !is_legal("h5", "f7"));
    // Nothing is stored by it.
    assert_eq!(trainer.turning_points().unwrap(), before);

    // As White, the player's chance is White's.
    let explored = known(&with_games(&[&missed()]), "");
    assert_eq!((explored.turn, explored.white), (Side::White, Some(95)));
    assert_eq!(explored.score, Some(Score::Pawns(800)));
    assert_eq!(next(&explored), Some(("Nxh4", "f3h4")));
}

#[test]
fn the_move_played_and_the_best_move_are_known_without_the_engine() {
    let trainer = with_games(&[&cost()]);
    let shown = trainer.turning_points().unwrap().turning_points.remove(0);

    let played = known(&trainer, &shown.played_uci);
    assert_eq!(played.verdict, Some(Verdict::Played));
    // Black had no chance after it: White mates in one.
    assert_eq!(played.white, Some(100));
    assert_eq!(played.score, Some(Score::Mate(1)));
    assert_eq!(next(&played), Some(("Qxf7#", "h5f7")));
    assert_eq!((played.turn, played.ended), (Side::White, false));
    let [step] = &played.steps[..] else {
        panic!("one move was tried");
    };
    assert_eq!((&step.shown, step.uci.as_str()), (&shown.played, "g8f6"));
    assert_eq!(step.position.last_move.as_ref(), Some(&shown.played));

    let best = known(&trainer, &shown.best_uci);
    assert_eq!(best.verdict, Some(Verdict::Best));
    assert_eq!((best.white, best.score), (Some(53), Some(Score::Pawns(30))));
    assert_eq!(next(&best), Some(("Qf3", "h5f3")));
    assert_eq!(best.steps[0].shown, shown.best);
}

#[test]
fn the_score_is_whites_whoever_the_player_is() {
    // Black is half a pawn behind with the best move, and five after the fork.
    let said = fork_allowed("d5c7 e8d8 c7a8", Score::Pawns(0));
    let as_black = with_games(&[&found(Side::Black, KNIGHT_FORK, said).0]);
    // White is eight pawns ahead by taking the queen, and a fifth without.
    let as_white = with_games(&[&missed()]);
    for (trainer, moves, pawns) in [
        (&as_black, "", 50),
        (&as_black, "f8d6", 50),
        (&as_black, "g8f6", 500),
        (&as_black, "g8f6 d5c7", 500),
        (&as_white, "", 800),
        (&as_white, "f3h4", 800),
        (&as_white, "b1c3", 20),
        (&as_white, "b1c3 h4e7", 20),
    ] {
        let score = known(trainer, moves).score;
        assert_eq!(score, Some(Score::Pawns(pawns)), "{moves}");
    }
}

/// White mates in two on the back rank, unless Black makes room for the king
/// first. No game led here.
fn back_rank() -> TurningPoint {
    TurningPoint {
        move_number: 30,
        start: "r5k1/p4ppp/1q6/8/8/8/4QPPP/4R1K1 b - - 0 30".into(),
        opponent_move: None,
        played: "a7a6".into(),
        best_line: vec!["h7h6".into()],
        answer_line: vec!["e2e8".into(), "a8e8".into(), "e1e8".into()],
        chance_before: 59,
        chance_after: 0,
        score_before: Some(Score::Pawns(100)),
        score_after: Some(Score::Mate(-2)),
        missed: false,
        gain: Some(Gain::MateInTwo),
        exercise: None,
    }
}

#[test]
fn a_stored_mate_comes_nearer_with_each_move_of_the_side_that_mates() {
    // In the line played, where the opponent mates.
    let trainer = with_games(&[&[back_rank()]]);
    let score = |moves| known(&trainer, moves).score;
    assert_eq!(score(""), Some(Score::Pawns(-100)));
    assert_eq!(score("a7a6"), Some(Score::Mate(2)));
    assert_eq!(score("a7a6 e2e8"), Some(Score::Mate(1)));
    // Black's move in between brings it no nearer.
    assert_eq!(score("a7a6 e2e8 a8e8"), Some(Score::Mate(1)));
    assert_eq!(score("a7a6 e2e8 a8e8 e1e8"), None);

    // In the best line, where the player mates: White is to move in the same
    // position, and does not see it.
    let as_white = TurningPoint {
        start: "r5k1/p4ppp/1q6/8/8/8/4QPPP/4R1K1 w - - 0 30".into(),
        played: "h2h3".into(),
        best_line: vec!["e2e8".into(), "a8e8".into(), "e1e8".into()],
        answer_line: vec!["h7h6".into()],
        chance_before: 100,
        chance_after: 41,
        score_before: Some(Score::Mate(2)),
        score_after: Some(Score::Pawns(-100)),
        ..back_rank()
    };
    let trainer = with_games(&[std::slice::from_ref(&as_white)]);
    let score = |moves| known(&trainer, moves).score;
    assert_eq!(score(""), Some(Score::Mate(2)));
    assert_eq!(score("e2e8"), Some(Score::Mate(1)));
    assert_eq!(score("e2e8 a8e8"), Some(Score::Mate(1)));
    assert_eq!(score("e2e8 a8e8 e1e8"), None);
    assert_eq!(score("h2h3"), Some(Score::Pawns(-100)));

    // The score after the move played is of the position after it, so that
    // move brings no mate nearer. The judge may say that the player mates
    // there, though no such move is a Turning Point.
    let point = TurningPoint {
        answer_line: ["h7h6", "e2e8", "a8e8", "e1e8"].map(str::to_owned).into(),
        score_after: Some(Score::Mate(3)),
        ..as_white
    };
    let trainer = with_games(&[&[point]]);
    let score = |moves| known(&trainer, moves).score;
    assert_eq!(score("h2h3"), Some(Score::Mate(3)));
    assert_eq!(score("h2h3 h7h6"), Some(Score::Mate(3)));
    assert_eq!(score("h2h3 h7h6 e2e8"), Some(Score::Mate(2)));

    // Where the Engine's line goes on past the mate it counted, the game is
    // not over, so the mate is one move away at the least.
    let point = TurningPoint {
        answer_line: vec!["h5f3".into(), "d7d6".into()],
        ..cost().remove(0)
    };
    let trainer = with_games(&[&[point]]);
    assert_eq!(known(&trainer, "g8f6").score, Some(Score::Mate(1)));
    assert_eq!(known(&trainer, "g8f6 h5f3").score, Some(Score::Mate(1)));
}

#[test]
fn the_stored_lines_are_followed_move_by_move() {
    let trainer = with_games(&[&cost()]);
    let along = known(&trainer, "g7g6 h5f3");
    assert_eq!((along.white, along.turn), (Some(53), Side::Black));
    assert_eq!(along.score, Some(Score::Pawns(30)));
    assert_eq!(next(&along), Some(("Nf6", "g8f6")));
    let tried: Vec<_> = along.steps.iter().map(|step| &step.shown.san).collect();
    assert_eq!(tried, ["g6", "Qf3"]);
    // What the first move was is said only while it is the only one.
    assert_eq!(along.verdict, None);

    // The line played ends in mate, which the rules judge.
    let mated = known(&trainer, "g8f6 h5f7");
    assert_eq!((mated.white, next(&mated)), (Some(100), None));
    // The chance alone tells how a game ended.
    assert_eq!(mated.score, None);
    assert_eq!((mated.turn, mated.ended), (Side::Black, true));
    assert_eq!(mated.legal_moves, []);
    assert_eq!(mated.verdict, None);
}

#[test]
fn the_engine_judges_where_a_stored_line_ends_and_off_the_lines() {
    let trainer = with_games(&[&cost()]);
    // The best line has no more moves.
    let (explored, waits) = unjudged(&trainer, "g7g6 h5f3 g8f6");
    assert_eq!(
        waits.position(),
        "r1bqkb1r/pppp1p1p/2n2np1/4p3/2B1P3/5Q2/PPPP1PPP/RNB1K1NR w KQkq - 2 5"
    );
    let says = lines(&[(Score::Pawns(100), "g1e2 d7d6"), (Score::Pawns(0), "d2d3")]);
    let judged = explored.clone().judged(&waits, &says);
    assert_eq!((judged.white, judged.judging), (Some(59), Judging::Engine));
    assert_eq!(judged.score, Some(Score::Pawns(100)));
    assert_eq!(next(&judged), Some(("Ne2", "g1e2")));
    let rest = |explored: Explored| (explored.steps, explored.turn, explored.legal_moves);
    assert_eq!(rest(judged), rest(explored.clone()));

    // The Engine is another program: a move that is not legal is not shown,
    // and no line at all is no judgement.
    let judged = explored
        .clone()
        .judged(&waits, &lines(&[(Score::Mate(-3), "g1g3")]));
    assert_eq!((judged.white, next(&judged)), (Some(0), None));
    assert_eq!(judged.score, Some(Score::Mate(-3)));
    let failed = explored.judged(&waits, &[]);
    assert_eq!((failed.white, failed.judging), (None, Judging::Busy));
    assert_eq!(failed.score, None);

    // The score is for the side to move, here Black.
    let (explored, waits) = unjudged(&trainer, "g7g6 h5f3 g8f6 g1e2");
    let says = lines(&[(Score::Pawns(100), "d7d6")]);
    let judged = explored.clone().judged(&waits, &says);
    assert_eq!((judged.white, judged.verdict), (Some(41), None));
    assert_eq!(judged.score, Some(Score::Pawns(-100)));
    assert_eq!(next(&judged), Some(("d6", "d7d6")));
    let judged = explored.judged(&waits, &lines(&[(Score::Mate(2), "d7d6")]));
    assert_eq!(
        (judged.white, judged.score),
        (Some(0), Some(Score::Mate(-2)))
    );

    // The best move is the best also where its line is no longer than that.
    let point = TurningPoint {
        best_line: vec!["g7g6".into()],
        ..cost().remove(0)
    };
    let (explored, waits) = unjudged(&with_games(&[&[point]]), "g7g6");
    assert_eq!(explored.verdict, Some(Verdict::Best));
    let judged = explored.judged(&waits, &lines(&[(Score::Mate(1), "h5f3")]));
    assert_eq!(
        (judged.white, judged.verdict),
        (Some(100), Some(Verdict::Best))
    );
    assert_eq!(judged.score, Some(Score::Mate(1)));
}

#[test]
fn another_move_costs_when_it_leaves_15_points_less_than_the_best() {
    // The game is even after it.
    for (chance_before, verdict) in [(65, Verdict::Costs), (64, Verdict::Holds)] {
        let point = TurningPoint {
            chance_before,
            ..cost().remove(0)
        };
        let trainer = with_games(&[&[point]]);
        let (explored, waits) = unjudged(&trainer, "d8e7");
        assert_eq!(explored.verdict, None, "not without a judgement");
        let judged = explored.judged(&waits, &lines(&[(Score::Pawns(0), "g1f3")]));
        assert_eq!(judged.verdict, Some(verdict), "{chance_before}");
        assert_eq!((judged.white, judged.judging), (Some(50), Judging::Engine));

        // A second move is not the one the player tried first.
        let (explored, waits) = unjudged(&trainer, "d8e7 g1f3");
        let judged = explored.judged(&waits, &lines(&[(Score::Pawns(0), "g8f6")]));
        assert_eq!(judged.verdict, None);
    }

    // White had 95 with the best move. The score is Black's, who is to move.
    let trainer = with_games(&[&missed()]);
    for (for_black, white, verdict) in [(-300, 75, Verdict::Costs), (-800, 95, Verdict::Holds)] {
        let (explored, waits) = unjudged(&trainer, "d2d4");
        let judged = explored.judged(&waits, &lines(&[(Score::Pawns(for_black), "h4e4")]));
        assert_eq!((judged.white, judged.verdict), (Some(white), Some(verdict)));
    }
}

/// White mates in several ways, and it is stalemate if the king or the queen
/// on g1 steps aside. No game led here.
fn two_queens() -> TurningPoint {
    TurningPoint {
        move_number: 60,
        start: "7k/4P3/5KQ1/8/8/8/8/6Q1 w - - 0 60".into(),
        opponent_move: None,
        played: "f6e6".into(),
        best_line: vec!["e7e8q".into()],
        answer_line: vec![],
        chance_before: 100,
        chance_after: 50,
        score_before: Some(Score::Mate(1)),
        score_after: Some(Score::Pawns(0)),
        missed: false,
        gain: None,
        exercise: None,
    }
}

#[test]
fn a_move_that_ends_the_game_is_judged_by_the_rules() {
    let trainer = with_games(&[&[two_queens()]]);
    let ended = |moves| {
        let explored = known(&trainer, moves);
        assert!(explored.ended && explored.legal_moves.is_empty(), "{moves}");
        assert_eq!((next(&explored), explored.turn), (None, Side::Black));
        assert_eq!(explored.score, None, "{moves}");
        (explored.white, explored.verdict)
    };
    // Another mate than the Engine's holds.
    assert_eq!(ended("g6g7"), (Some(100), Some(Verdict::Holds)));
    // Stalemate, by the move played and by another.
    assert_eq!(ended("f6e6"), (Some(50), Some(Verdict::Played)));
    assert_eq!(ended("g1a1"), (Some(50), Some(Verdict::Costs)));

    // White is mated: in one move after the move played, and then the game
    // is over.
    let point = TurningPoint {
        start: "rnbqkbnr/pppp1ppp/8/4p3/8/5P2/PPPPP1PP/RNBQKBNR w KQkq - 0 2".into(),
        played: "g2g4".into(),
        best_line: vec!["e2e4".into()],
        answer_line: vec!["d8h4".into()],
        score_before: Some(Score::Pawns(-50)),
        score_after: Some(Score::Mate(-1)),
        ..two_queens()
    };
    let trainer = with_games(&[&[point]]);
    assert_eq!(known(&trainer, "g2g4").score, Some(Score::Mate(-1)));
    let mated = known(&trainer, "g2g4 d8h4");
    assert_eq!((mated.white, mated.ended), (Some(0), true));
    assert_eq!(mated.score, None);
}

#[test]
fn a_pawn_that_reaches_the_last_rank_becomes_a_queen() {
    let trainer = with_games(&[&[two_queens()]]);
    let explored = known(&trainer, "e7e8");
    let step = &explored.steps[0];
    assert_eq!(
        (step.shown.san.as_str(), step.uci.as_str()),
        ("e8=Q#", "e7e8q")
    );
    let mut pieces = step.position.pieces.iter();
    assert!(pieces.any(|placed| (placed.piece.as_str(), placed.square.as_str()) == ("wQ", "e8")));
    // It is the stored best move, though that one says what the pawn becomes.
    assert_eq!(explored.verdict, Some(Verdict::Best));
    assert_eq!(known(&trainer, "e7e8q"), explored);
}

#[test]
fn a_move_that_is_not_legal_or_a_turning_point_that_is_not_there_gives_nothing() {
    let trainer = with_games(&[&cost()]);
    // The last one: the pawn on g6 is in the way of the mate.
    for moves in [
        "g8f5",
        "e2e4",
        "g8f6q",
        "nonsense",
        "g8f6 g8f6",
        "g7g6 h5f7",
    ] {
        assert_eq!(explore(&trainer, moves), None, "{moves}");
    }
    let id = trainer.turning_points().unwrap().turning_points[0].id;
    assert_eq!(trainer.explore_turning_point(id + 1, &[]).unwrap(), None);
}

#[test]
fn advice_needs_three_games_with_the_same() {
    let piece = point(Some(Gain::Piece), true);
    // Twice in one game is one game.
    let twice = [piece.clone(), piece.clone()];
    assert_eq!(advice(&[&twice, &twice, &[]]), []);
    let expected = Advice {
        gain: Gain::Piece,
        missed: true,
        games: 3,
        of_games: 4,
        train: OWN,
    };
    assert_eq!(advice(&[&twice, &twice, &[], &twice]), [expected]);

    // Missing it and allowing it are two things, and what has no name gives none.
    let allowed = [point(Some(Gain::Piece), false)];
    let unnamed = [point(None, true)];
    let games: [&[_]; 7] = [
        &twice, &twice, &allowed, &allowed, &unnamed, &unnamed, &unnamed,
    ];
    assert_eq!(advice(&games), []);
}

#[test]
fn advice_is_at_most_three_with_the_most_games_first_and_a_motif_each() {
    let games = |counts: &[(Gain, bool, usize)]| {
        let games = counts.iter().flat_map(|&(gain, missed, games)| {
            std::iter::repeat_n(vec![point(Some(gain), missed)], games)
        });
        games.collect::<Vec<_>>()
    };
    let train = |counts: &[(Gain, bool, usize)]| {
        let games = games(counts);
        let games: Vec<_> = games.iter().map(Vec::as_slice).collect();
        let advice = advice(&games).into_iter();
        advice.map(|it| (it.train, it.games)).collect::<Vec<_>>()
    };
    assert_eq!(
        train(&[
            (Gain::DiscoveredAttack, true, 3),
            (Gain::Skewer, false, 4),
            (Gain::Fork, false, 6),
            (Gain::Pin, true, 5),
        ]),
        [(Motif::Fork, 6), (Motif::Pin, 5), (Motif::Skewer, 4)]
    );
    // Mate that is allowed trains the defence, in one move or in two.
    assert_eq!(
        train(&[
            (Gain::MateInOne, true, 3),
            (Gain::MateInTwo, false, 4),
            (Gain::MateInOne, false, 5),
            (Gain::MateInTwo, true, 3),
            (Gain::Fork, true, 3),
            (Gain::Fork, false, 4),
        ]),
        [
            (Motif::DefendAgainstMate, 5),
            (Motif::Fork, 4),
            (Motif::MateInOne, 3)
        ]
    );
    assert_eq!(
        train(&[
            (Gain::MateInTwo, true, 3),
            (Gain::DiscoveredAttack, false, 3)
        ]),
        [(Motif::MateInTwo, 3), (Motif::DiscoveredAttack, 3)]
    );
}

#[test]
fn advice_is_made_from_the_40_games_that_ended_last() {
    let pin = [point(Some(Gain::Pin), true)];
    let mut games: Vec<&[TurningPoint]> = vec![&pin[..]; 3];
    games.resize(40, &[]);
    let advice = |games: &[&[TurningPoint]]| {
        let advice = self::advice(games).into_iter();
        advice.map(|it| (it.games, it.of_games)).collect::<Vec<_>>()
    };
    assert_eq!(advice(&games), [(3, 40)]);
    games.push(&[]);
    assert_eq!(advice(&games), []);
}

#[test]
fn a_beginner_is_not_shown_what_has_no_name_at_once() {
    let mut trainer = with_games(&[&[point(None, false)]]);
    for (level, shows_unnamed) in [
        (Level::Beginner, false),
        (Level::Improving, true),
        (Level::Experienced, true),
    ] {
        trainer.set_level(level).unwrap();
        let screen = trainer.turning_points().unwrap();
        assert_eq!(screen.shows_unnamed, shows_unnamed);
        // They are sent all the same.
        assert_eq!(screen.turning_points.len(), 1);
    }
}

#[test]
fn without_games_the_motif_has_nothing_to_train() {
    let mut trainer = trainer();
    let expected = MotifSummary {
        motif: OWN,
        total: 0,
        fetched: 0,
        next_pack: None,
        solved: 0,
        due: 0,
        returns_in_days: None,
        is_started: false,
    };
    assert_eq!(own(&trainer), expected);
    assert_eq!(OWN.name(), "your-games");
    assert!(trainer.examples(OWN).is_empty());
    assert_eq!(trainer.start_exercises(Some(OWN)).unwrap(), None);
    // There is no Pack to fetch, so no wait starts.
    assert_eq!(trainer.start_fetch(OWN).unwrap(), None);
    let screen = trainer.exercises_screen().unwrap();
    assert_eq!(screen.fetch_opens_in_minutes, None);
    let screen = trainer.turning_points().unwrap();
    assert_eq!(
        (screen.games, screen.first_day, screen.last_day),
        (0, None, None)
    );
    assert_eq!(screen.turning_points, []);
}

#[test]
fn no_file_or_pack_has_exercises_from_the_players_games() {
    let rows = "a,7k/p5pp/8/8/8/8/4Q1PP/3R2K1 b - - 0 1,a7a6 d1d8";
    let open = |content: Content| {
        let calendar = Calendar::starting_in_january();
        Trainer::with_content(calendar.environment(Path::new(":memory:")), content)
    };
    let files = [ExerciseFile {
        motif: OWN,
        level: Level::Beginner,
        rows,
    }];
    let in_files = Content {
        exercises: &files,
        ..Content::default()
    };
    assert!(open(in_files).is_err());
    let in_packs = Content {
        packs: Some("your-games,beginner,1,2,40,aa"),
        ..Content::default()
    };
    assert!(open(in_packs).is_err());
}

#[test]
fn the_better_move_is_found_after_the_opponents_last_move() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"));
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    trainer
        .save_gone_through(&account, on(9), Speed::Blitz, &missed())
        .unwrap();
    let view = trainer.start_exercises(Some(OWN)).unwrap().unwrap();
    assert_eq!((view.motif, view.side), (Some(OWN), Side::White));
    assert_eq!((view.turn, view.moves_left), (Turn::Player, 1));
    assert_eq!(view.position.last_move.as_ref().unwrap().san, "Qh4");
    let in_game = view.in_game.clone().unwrap();
    assert_eq!(
        (in_game.kind, in_game.side),
        (ExerciseKind::Better, Side::White)
    );
    assert_eq!((in_game.san.as_str(), in_game.move_number), ("Nc3", 3));
    assert_eq!(in_game.day, "2026-01-09");

    // The move from the game is a Wrong Move like any other.
    let result = trainer.play_exercise_move("b1", "c3", 0).unwrap();
    assert!(matches!(result.outcome, MoveOutcome::WrongMove { .. }));
    let solved = solve(&mut trainer, &view);
    assert_eq!(solved.position.last_move.as_ref().unwrap().san, "Nxh4");
    assert_eq!(solved.in_game, Some(in_game.clone()));

    // The player can go on from there at the Turning Point: no move leads to
    // where the Exercise starts, and the move that solved it to where it ends.
    let point = &trainer.turning_points().unwrap().turning_points[0];
    assert_eq!(in_game.turning_point, point.id);
    assert_eq!(in_game.before, [] as [&str; 0]);
    let line = ["f3h4".to_owned()];
    let (explored, _) = trainer
        .explore_turning_point(in_game.turning_point, &line)
        .unwrap()
        .unwrap();
    assert_eq!(explored.steps[0].position, solved.position);
}

#[test]
fn the_answer_is_found_from_the_opponents_side() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"));
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    trainer
        .save_gone_through(&account, on(12), Speed::Blitz, &cost())
        .unwrap();
    let view = trainer.start_exercises(Some(OWN)).unwrap().unwrap();
    // The player had Black, and their own move is the last one.
    assert_eq!((view.side, view.moves_left), (Side::White, 1));
    assert_eq!(view.position.last_move.as_ref().unwrap().san, "Nf6");
    let in_game = view.in_game.clone().unwrap();
    assert_eq!(
        (in_game.kind, in_game.side),
        (ExerciseKind::Answer, Side::Black)
    );
    assert_eq!((in_game.san.as_str(), in_game.move_number), ("Nf6", 3));
    let solved = solve(&mut trainer, &view);
    assert_eq!(solved.position.last_move.as_ref().unwrap().san, "Qxf7#");

    // At the Turning Point, the player's own move leads to where the Exercise
    // starts.
    assert_eq!(in_game.before, ["g8f6"]);
    let line = ["g8f6".to_owned(), "h5f7".to_owned()];
    let (explored, _) = trainer
        .explore_turning_point(in_game.turning_point, &line)
        .unwrap()
        .unwrap();
    assert_eq!(explored.steps[1].position, solved.position);
}

#[test]
fn any_mate_solves_an_exercise_from_a_game() {
    // The judge prefers to take the knight, but the mate is right too.
    let mut said = mate_allowed();
    said[3] = careful(
        6,
        &[(Score::Pawns(900), "c4f7 e8e7"), (Score::Pawns(0), "h5f3")],
    );
    let points = found(Side::Black, SCHOLARS_MATE, said).0;
    assert_eq!(points[0].exercise, Some(ExerciseKind::Answer));
    assert_eq!(points[0].answer_line[0], "c4f7");
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"));
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    trainer
        .save_gone_through(&account, on(12), Speed::Blitz, &points)
        .unwrap();
    let view = trainer.start_exercises(Some(OWN)).unwrap().unwrap();
    solve(&mut trainer, &view);
}

#[test]
fn a_move_that_was_shown_on_request_is_not_one_that_was_found() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"));
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    trainer
        .save_gone_through(&account, on(9), Speed::Blitz, &missed())
        .unwrap();
    let view = trainer.start_exercises(Some(OWN)).unwrap().unwrap();
    assert_eq!((view.next_move.as_ref(), view.wrong_moves), (None, 0));

    // The arrow comes at once, and asking again costs nothing more.
    let shown = trainer.show_exercise_move(0).unwrap();
    assert_eq!(shown.next_move.as_ref().unwrap().san, "Nxh4");
    assert_eq!((shown.wrong_moves, shown.turn), (1, Turn::Player));
    assert_eq!(trainer.show_exercise_move(0).unwrap(), shown);

    // It returns as after a Wrong Move: at the end of the session, and the next day.
    let solved = solve(&mut trainer, &view);
    assert_eq!(trainer.show_exercise_move(0).unwrap(), solved);
    let again = trainer.next_exercise().unwrap().unwrap();
    solve(&mut trainer, &again);
    assert_eq!(trainer.next_exercise().unwrap(), None);
    assert_eq!(own(&trainer).returns_in_days, Some(1));
    assert!(trainer.show_exercise_move(0).is_err());
}

#[test]
fn a_missed_exercise_from_a_game_returns_after_1_3_and_7_days() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, &database);
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    trainer
        .save_gone_through(&account, on(9), Speed::Blitz, &missed())
        .unwrap();
    let due = |trainer: &Trainer| trainer.start_screen().unwrap().due_exercises;

    let view = trainer.start_exercises(Some(OWN)).unwrap().unwrap();
    trainer.play_exercise_move("b1", "c3", 0).unwrap();
    solve(&mut trainer, &view);
    // It returns at the end of the session, which does not count.
    let again = trainer.next_exercise().unwrap().unwrap();
    solve(&mut trainer, &again);
    assert_eq!(trainer.next_exercise().unwrap(), None);
    assert_eq!((own(&trainer).returns_in_days, due(&trainer)), (Some(1), 0));
    assert!(own(&trainer).is_started);

    for (days, returns_in_days) in [(1, Some(3)), (3, Some(7)), (7, None)] {
        calendar.advance(days - 1);
        assert_eq!(trainer.start_exercises(Some(OWN)).unwrap(), None);
        calendar.advance(1);
        assert_eq!((own(&trainer).due, due(&trainer)), (1, 1));
        // After a restart too: the id is the same.
        trainer = open(&calendar, &database);
        // On Today it is asked with the others that are Due, and named when solved.
        let view = trainer.start_due_exercises().unwrap().unwrap();
        assert_eq!((view.motif, &view.in_game), (None, &None));
        let solved = solve(&mut trainer, &view);
        assert_eq!(solved.motif, Some(OWN));
        assert_eq!(solved.in_game.unwrap().san, "Nc3");
        assert_eq!(own(&trainer).returns_in_days, returns_in_days);
        assert_eq!(due(&trainer), 0);
    }
    assert_eq!(own(&trainer).solved, 1);
}

#[test]
fn mixed_exercises_have_those_from_games_once_they_are_started() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"));
    let account = lichess("zoe");
    trainer.add_account(&account).unwrap();
    let offered = |trainer: &Trainer| trainer.exercises_screen().unwrap().mixed_exercises;
    let first = trainer.start_exercises(Some(Motif::MateInOne)).unwrap();
    solve_all(&mut trainer, first);
    assert!(!offered(&trainer));

    // With Exercises, but none tried.
    trainer
        .save_gone_through(&account, on(9), Speed::Blitz, &missed())
        .unwrap();
    assert!(!offered(&trainer));
    let first = trainer.start_exercises(None).unwrap();
    assert_eq!(first.as_ref().unwrap().progress.total, 1);

    let first = trainer.start_exercises(Some(OWN)).unwrap();
    solve_all(&mut trainer, first);
    assert!(offered(&trainer));
    let first = trainer.start_exercises(None).unwrap().unwrap();
    assert_eq!((first.progress.total, first.motif), (2, None));
    assert_eq!(first.in_game, None);
    let solved = solve_all(&mut trainer, Some(first));
    let mut motifs: Vec<_> = solved.iter().map(|it| it.motif.unwrap()).collect();
    motifs.sort_by_key(|motif| motif.name());
    assert_eq!(motifs, [Motif::MateInOne, OWN]);
    for it in solved {
        assert_eq!(it.in_game.is_some(), it.motif == Some(OWN));
    }

    // Without Exercises again.
    trainer.remove_account(&account).unwrap();
    assert!(!offered(&trainer));
    let first = trainer.start_exercises(None).unwrap();
    assert_eq!(first.unwrap().progress.total, 1);
}

#[test]
fn exercises_from_games_are_the_same_at_every_level() {
    let calendar = Calendar::starting_in_january();
    let (mut trainer, _) = with_two_games(&calendar, Path::new(":memory:"));
    let view = trainer.start_exercises(Some(OWN)).unwrap().unwrap();
    let wrong = view.legal_moves.iter().find(|m| m.from == "a2").unwrap();
    trainer.play_exercise_move("a2", &wrong.to, 0).unwrap();
    calendar.advance(1);
    let at_beginner = own(&trainer);
    assert_eq!((at_beginner.total, at_beginner.due), (2, 1));
    for level in [Level::Improving, Level::Experienced] {
        trainer.set_level(level).unwrap();
        assert_eq!(own(&trainer), at_beginner);
        assert_eq!(trainer.start_screen().unwrap().due_exercises, 1);
        let first = trainer.start_exercises(Some(OWN)).unwrap().unwrap();
        assert_eq!(first.progress.total, 2);
    }
    // The one that ships is at Beginner only.
    let motifs = trainer.exercises_screen().unwrap().motifs;
    assert_eq!(motifs[0].total, 0);
}

#[test]
fn the_player_waits_between_fetches_of_the_engine_as_for_packs() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, &database);
    let wait = |trainer: &Trainer| trainer.engine_fetch_opens_in_minutes().unwrap();
    assert_eq!(wait(&trainer), None);
    // It has failed until it is in place, also if the app is closed.
    for minutes in [10, 20, 40] {
        assert!(trainer.start_engine_fetch().unwrap());
        assert_eq!(wait(&trainer), Some(minutes));
        calendar.advance_minutes(i64::from(minutes) - 1);
        trainer = open(&calendar, &database);
        assert_eq!(wait(&trainer), Some(1));
        assert!(!trainer.start_engine_fetch().unwrap());
        calendar.advance_minutes(1);
    }
    assert!(trainer.start_engine_fetch().unwrap());
    trainer.engine_fetched().unwrap();
    assert_eq!(wait(&trainer), Some(10));
    // Packs have a wait of their own.
    let screen = trainer.exercises_screen().unwrap();
    assert_eq!(screen.fetch_opens_in_minutes, None);
    // So has Maia-3.
    assert_eq!(trainer.maia_fetch_opens_in_minutes().unwrap(), None);
    assert!(trainer.start_maia_fetch().unwrap());
    assert!(!trainer.start_maia_fetch().unwrap());
    trainer.maia_fetched().unwrap();
    assert_eq!(trainer.maia_fetch_opens_in_minutes().unwrap(), Some(10));
    calendar.advance_minutes(10);
    assert!(trainer.start_engine_fetch().unwrap());
    assert_eq!(wait(&trainer), Some(10));
}
