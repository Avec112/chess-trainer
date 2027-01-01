//! Turning Points: the moves in the player's own games that left them a much
//! lower chance of winning than the best move, as an Engine judges it. The
//! Trainer never starts the Engine. It is given a `Judge`.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet},
    iter,
};

use cozy_chess::{Board, Color, GameStatus, Move, util};
use jiff::{Timestamp, tz::TimeZone};
use serde::Serialize;

use crate::{
    Game, Motif, MotifSummary, PlayedMove, Position, Selection, Side, SquareMove,
    exercise::{Exercise, PlayedInGame, describe},
    play_on::{moves_left, try_moves},
    position::play_uci,
    tactics,
};

/// How many points lower the chance of winning must be after the player's move
/// than after the best one. Lichess draws the same line.
const THRESHOLD: f64 = 15.0;
/// How far under that line a quick judgement may be for a careful one to follow.
const QUICK_MARGIN: f64 = 5.0;
/// How far under their chance before the opponent's last move the player may
/// be after their own, for a chance to be missed.
const MISSED_MARGIN: f64 = 5.0;
/// One move is clearly best when the second best is more than this many points
/// behind, as when Lichess makes its puzzles.
const EXERCISE_MARGIN: f64 = 35.0;
/// How many positions the Engine may search. To be tuned when it is measured.
const QUICK_NODES: u32 = 150_000;
const CAREFUL_NODES: u32 = 1_500_000;
/// For the opponent's moves: few positions, and many moves to choose from.
const SHALLOW_NODES: u32 = 50_000;
const SHALLOW_LINES: u32 = 10;
/// How many pawns better off a side must end by taking, for a piece that could
/// be taken to be what was there.
const PAWNS_FOR_A_PIECE: i32 = 2;

/// The games that advice is made from: those that ended last.
const GAMES_FOR_ADVICE: usize = 40;
/// The fewest games something must return in to give advice. Fewer may be chance.
const FEWEST_GAMES: usize = 3;
const MOST_ADVICE: usize = 3;

/// How an Engine values a position for one side: the side to move, in what a
/// `Judge` answers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Score {
    /// How far ahead, in hundredths of a pawn.
    Pawns(i32),
    /// The moves until mate. Negative when that side is the one mated.
    Mate(i32),
}

impl Score {
    /// The chance of winning for that side, from 0 to 100, by the formula
    /// Lichess uses. More than ten pawns ahead makes no difference.
    pub fn chance(self) -> f64 {
        match self {
            Self::Pawns(hundredths) => {
                let hundredths = f64::from(hundredths.clamp(-1000, 1000));
                100.0 / (1.0 + (-0.00368208 * hundredths).exp())
            }
            Self::Mate(moves) if moves > 0 => 100.0,
            Self::Mate(_) => 0.0,
        }
    }

    /// The same for the other side.
    fn turned(self) -> Self {
        match self {
            Self::Pawns(hundredths) => Self::Pawns(hundredths.saturating_neg()),
            Self::Mate(moves) => Self::Mate(moves.saturating_neg()),
        }
    }

    /// The same for White, when it is for `side`.
    fn for_white(self, side: Color) -> Self {
        match side {
            Color::White => self,
            Color::Black => self.turned(),
        }
    }

    /// The same where the game goes on after `made` more moves by the side
    /// that mates: each brings the mate one move nearer, but never nearer
    /// than one, since the game is not over.
    fn nearer(self, made: usize) -> Self {
        let made = made as i32;
        match self {
            Self::Mate(moves) if moves > 0 => Self::Mate((moves - made).max(1)),
            Self::Mate(moves) => Self::Mate((moves + made).min(-1)),
            pawns => pawns,
        }
    }
}

/// A line the Engine expects, and how it values the position by it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JudgedLine {
    pub score: Score,
    /// Written as `e2e4`, and `e1g1` for castling.
    pub moves: Vec<String>,
}

/// How much work the Engine puts into a position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Care {
    Quick,
    Careful,
    /// Not to judge a position, but to find moves for an opponent.
    Shallow,
}

impl Care {
    /// How many positions the Engine may search.
    pub fn nodes(self) -> u32 {
        match self {
            Self::Quick => QUICK_NODES,
            Self::Careful => CAREFUL_NODES,
            Self::Shallow => SHALLOW_NODES,
        }
    }

    /// How many of its best lines the Engine must return.
    pub fn lines(self) -> u32 {
        match self {
            Self::Quick => 1,
            Self::Careful => 2,
            Self::Shallow => SHALLOW_LINES,
        }
    }
}

/// The player cancelled, or the Engine failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stopped;

/// Something that judges positions, such as the Engine.
pub trait Judge {
    /// The best lines in a position in FEN, the best first, as many as `care`
    /// asks for. Fewer if there are fewer legal moves.
    fn judge(&mut self, position: &str, care: Care) -> Result<Vec<JudgedLine>, Stopped>;

    /// Told how far a game has come, before each part of the work on it:
    /// `step` of `steps`, which never goes back and is never of 0.
    fn reached(&mut self, _step: usize, _steps: usize) {}
}

/// What there was to gain at a Turning Point: for the player when a chance was
/// missed, and for the opponent when the move cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Gain {
    MateInOne,
    MateInTwo,
    Fork,
    Pin,
    Skewer,
    DiscoveredAttack,
    /// A piece or a pawn that could be taken.
    Piece,
}

impl Gain {
    const ALL: [Self; 7] = [
        Self::MateInOne,
        Self::MateInTwo,
        Self::Fork,
        Self::Pin,
        Self::Skewer,
        Self::DiscoveredAttack,
        Self::Piece,
    ];

    /// The name it is stored under, the same as in the UI. Those that are
    /// Motifs too have the name of the Motif.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::MateInOne => "mate-in-one",
            Self::MateInTwo => "mate-in-two",
            Self::Fork => "fork",
            Self::Pin => "pin",
            Self::Skewer => "skewer",
            Self::DiscoveredAttack => "discovered-attack",
            Self::Piece => "piece",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|gain| gain.name() == name)
    }

    /// The Motif to train when this returns in the player's games.
    fn train(self, missed: bool) -> Motif {
        match self {
            Self::MateInOne if missed => Motif::MateInOne,
            Self::MateInTwo if missed => Motif::MateInTwo,
            Self::MateInOne | Self::MateInTwo => Motif::DefendAgainstMate,
            Self::Fork => Motif::Fork,
            Self::Pin => Motif::Pin,
            Self::Skewer => Motif::Skewer,
            Self::DiscoveredAttack => Motif::DiscoveredAttack,
            Self::Piece => Motif::YourGames,
        }
    }
}

/// What the player finds in an Exercise made from a Turning Point.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ExerciseKind {
    /// The best move, in place of the one they played.
    Better,
    /// The opponent's best answer to the move they played.
    Answer,
}

impl ExerciseKind {
    /// The name it is stored under, the same as in the UI.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Self::Better => "better",
            Self::Answer => "answer",
        }
    }

    pub(crate) fn from_name(name: &str) -> Option<Self> {
        [Self::Better, Self::Answer]
            .into_iter()
            .find(|kind| kind.name() == name)
    }
}

/// A move by the player that left them a much lower chance of winning than the
/// best move. Moves are written as `e2e4`, and `e1g1` for castling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TurningPoint {
    /// As players number moves.
    pub move_number: u32,
    /// The position before the opponent's last move, in FEN. The one before the
    /// player's move if that is the first of the game.
    pub start: String,
    /// The opponent's last move. `None` before the first move of the game.
    pub opponent_move: Option<String>,
    /// The move the player played.
    pub played: String,
    /// What the Engine expects from the position before the player's move. It
    /// starts with the best move, and is never empty.
    pub best_line: Vec<String>,
    /// What the Engine expects after the move the player played. It starts with
    /// the opponent's best answer. Empty if the move ended the game.
    pub answer_line: Vec<String>,
    /// The player's chance of winning with the best move, from 0 to 100.
    pub chance_before: i32,
    /// The same after the move they played.
    pub chance_after: i32,
    /// The Engine's score for the player with the best move. `None` if it was
    /// stored before scores were kept.
    pub score_before: Option<Score>,
    /// The same after the move they played.
    pub score_after: Option<Score>,
    /// Whether it is a chance the opponent gave and the player did not take.
    /// If not, the move cost something.
    pub missed: bool,
    /// `None` when the rules of chess cannot tell what was there.
    pub gain: Option<Gain>,
    /// `None` when no move is clearly best.
    pub exercise: Option<ExerciseKind>,
}

/// What a `Judge` says about a position where the game goes on.
struct Judgement {
    /// The best line, as far as its moves are legal. Never empty.
    line: Vec<String>,
    score: Score,
    /// For the side to move.
    chance: f64,
    /// Whether the best move is clearly best. Never in a quick judgement, which
    /// has one line.
    is_clear: bool,
}

fn ask(judge: &mut dyn Judge, board: &Board, care: Care) -> Result<Judgement, Stopped> {
    let lines = judge.judge(&board.to_string(), care)?;
    let best = lines.first().ok_or(Stopped)?;
    // The Engine is another program, so what it says is checked.
    let legal = follow(board, &best.moves).len();
    if legal == 0 {
        return Err(Stopped);
    }
    let chance = best.score.chance();
    let second = lines.get(1).map(|second| second.score.chance());
    Ok(Judgement {
        line: best.moves[..legal].to_vec(),
        score: best.score,
        chance,
        is_clear: second.is_some_and(|second| chance - second > EXERCISE_MARGIN),
    })
}

/// Each move of a line with the position after it, as far as the moves are legal.
fn follow(board: &Board, line: &[String]) -> Vec<(PlayedMove, Board)> {
    let followed = line.iter().scan(board.clone(), |board, uci| {
        let (played, after) = play_uci(board, uci)?;
        let played = describe(board, played);
        *board = after.clone();
        Some((played, after))
    });
    followed.collect()
}

/// The chance of winning for the side to move where the rules have ended the
/// game, which the Engine is not asked about. `None` while it goes on.
pub(crate) fn chance_at_end(board: &Board) -> Option<f64> {
    match board.status() {
        GameStatus::Ongoing => None,
        GameStatus::Drawn => Some(50.0),
        GameStatus::Won => Some(0.0),
    }
}

/// The positions of a line: the one it starts from, and the one after each move.
fn positions(board: &Board, line: &[String]) -> Vec<Board> {
    let after = follow(board, line).into_iter().map(|(_, after)| after);
    iter::once(board.clone()).chain(after).collect()
}

/// Whether the move that led to the position after so many moves took something.
fn takes(positions: &[Board], moves: usize) -> bool {
    positions[moves].occupied().len() < positions[moves - 1].occupied().len()
}

/// How far ahead a side is in a line when the taking is over: three moves in
/// or later, where the next move takes nothing. `None` if the line ends before
/// that, since more may be taken after it.
fn ahead_after_taking(positions: &[Board], side: Color) -> Option<i32> {
    let last = positions.len() - 1;
    // Where the line ends, it is the last move that must take nothing.
    let over = (3..=last).find(|&moves| !takes(positions, (moves + 1).min(last)))?;
    Some(tactics::ahead(&positions[over], side))
}

/// What was there at a Turning Point, when the rules of chess can tell: for
/// the player in the best line when a chance was missed, and for the opponent
/// in the answer to the move played when it cost. `answer` is `None` if that
/// move ended the game.
fn gain(
    board: &Board,
    best: &Judgement,
    played: &str,
    after: &Board,
    answer: Option<&Judgement>,
    missed: bool,
) -> Option<Gain> {
    let (start, judged) = if missed {
        (board, best)
    } else {
        (after, answer?)
    };
    match judged.score {
        Score::Mate(1) => return Some(Gain::MateInOne),
        Score::Mate(2) => return Some(Gain::MateInTwo),
        _ => {}
    }
    let line = &judged.line[..judged.line.len().min(3)];
    let tactic = tactics::find(start, &line.join(" "));
    let takes_piece = || {
        let played = iter::once(played.to_owned()).chain(answer?.line.iter().cloned());
        let played = positions(board, &played.collect::<Vec<_>>());
        let best = positions(board, &best.line);
        let side = board.side_to_move();
        let stood = tactics::ahead(board, side);
        let by_best = ahead_after_taking(&best, side)?;
        let by_played = ahead_after_taking(&played, side)?;
        // The side that takes must end better off than by the other line, since
        // both may take back in the middle of an exchange, and than the player
        // stood, since the other line may be the one that gains.
        let (is_taken, gained) = if missed {
            (takes(&best, 1), by_best - stood)
        } else {
            (takes(&played, 2), stood - by_played)
        };
        let gained = gained.min(by_best - by_played);
        (is_taken && gained >= PAWNS_FOR_A_PIECE).then_some(Gain::Piece)
    };
    tactic
        .and_then(|motif| Gain::from_name(motif.name()))
        .or_else(takes_piece)
}

/// The Turning Points in a game, in the order they came. A move that cannot be
/// read ends the game there.
pub fn turning_points(game: &Game, judge: &mut dyn Judge) -> Result<Vec<TurningPoint>, Stopped> {
    let mut boards = vec![Board::default()];
    let mut moves = vec![];
    for san in game.moves.split_whitespace() {
        let board = &boards[boards.len() - 1];
        let Ok(played) = util::parse_san_move(board, san) else {
            break;
        };
        moves.push(util::display_uci_move(board, played).to_string());
        let mut after = board.clone();
        after.play(played);
        boards.push(after);
    }
    // The player's chance in each position, and the move a quick judgement
    // prefers there.
    // The game is gone through twice, and each time is half the work.
    let steps = 2 * boards.len();
    let mut quick = vec![];
    for (index, board) in boards.iter().enumerate() {
        judge.reached(index, steps);
        let (chance, best) = match chance_at_end(board) {
            Some(chance) => (chance, None),
            None => {
                let mut judged = ask(judge, board, Care::Quick)?;
                (judged.chance, Some(judged.line.swap_remove(0)))
            }
        };
        let is_players = game.side.is_to_move(board);
        quick.push((if is_players { chance } else { 100.0 - chance }, best));
    }

    let mut found = vec![];
    for (ply, played) in moves.iter().enumerate() {
        judge.reached(boards.len() + ply, steps);
        let (board, after) = (&boards[ply], &boards[ply + 1]);
        let (chance, best) = &quick[ply];
        let looks_like_one = game.side.is_to_move(board)
            && best.as_ref().is_some_and(|best| best != played)
            && chance - quick[ply + 1].0 >= THRESHOLD - QUICK_MARGIN;
        if !looks_like_one {
            continue;
        }
        let before = ask(judge, board, Care::Careful)?;
        if before.line[0] == *played {
            continue;
        }
        let (answer, chance_after) = match chance_at_end(after) {
            Some(chance) => (None, 100.0 - chance),
            None => {
                let answer = ask(judge, after, Care::Careful)?;
                let chance = 100.0 - answer.chance;
                (Some(answer), chance)
            }
        };
        if before.chance - chance_after < THRESHOLD {
            continue;
        }
        let earlier = ply.checked_sub(1);
        let missed =
            earlier.is_some_and(|earlier| chance_after >= quick[earlier].0 - MISSED_MARGIN);
        found.push(TurningPoint {
            move_number: ply as u32 / 2 + 1,
            start: boards[earlier.unwrap_or(ply)].to_string(),
            opponent_move: earlier.map(|earlier| moves[earlier].clone()),
            played: played.clone(),
            gain: gain(board, &before, played, after, answer.as_ref(), missed),
            exercise: match &answer {
                Some(answer) if !missed && answer.is_clear => Some(ExerciseKind::Answer),
                _ if before.is_clear => Some(ExerciseKind::Better),
                _ => None,
            },
            chance_before: before.chance.round() as i32,
            chance_after: chance_after.round() as i32,
            score_before: Some(before.score),
            // With no answer the move ended the game, and in a draw: one
            // that mates is no Turning Point.
            score_after: Some(match &answer {
                Some(answer) => answer.score.turned(),
                None => Score::Pawns(0),
            }),
            missed,
            best_line: before.line,
            answer_line: answer.map(|answer| answer.line).unwrap_or_default(),
        });
    }
    Ok(found)
}

/// A Turning Point as it is stored, with when its game ended.
pub(crate) struct StoredTurningPoint {
    pub(crate) id: i64,
    pub(crate) game_id: i64,
    pub(crate) ended_at: Timestamp,
    pub(crate) point: TurningPoint,
}

/// The day a game ended where the player is, such as `2026-12-27`.
pub(crate) fn day(ended_at: Timestamp, zone: &TimeZone) -> String {
    ended_at.to_zoned(zone.clone()).date().to_string()
}

/// The positions around a Turning Point.
struct Scene {
    opponent_move: Option<PlayedMove>,
    /// The position before the player's move.
    before: Board,
    played: PlayedMove,
    after: Board,
}

impl Scene {
    /// `None` if what is stored is not legal.
    fn read(point: &TurningPoint) -> Option<Self> {
        let start = Board::from_fen(&point.start, false).ok()?;
        let (opponent_move, before) = match &point.opponent_move {
            Some(uci) => {
                let (played, after) = play_uci(&start, uci)?;
                (Some(describe(&start, played)), after)
            }
            None => (None, start),
        };
        let (played, after) = play_uci(&before, &point.played)?;
        Some(Self {
            opponent_move,
            played: describe(&before, played),
            before,
            after,
        })
    }
}

/// The Exercise that a Turning Point gives, if one move is clearly best in it.
/// The id is that of the row, which never changes. No Pack has the same, since
/// tries are stored with the Motif.
pub(crate) fn exercise(stored: &StoredTurningPoint, zone: &TimeZone) -> Option<Exercise> {
    let point = &stored.point;
    let kind = point.exercise?;
    let scene = Scene::read(point)?;
    let mut moves: Vec<&str> = point.opponent_move.iter().map(String::as_str).collect();
    match kind {
        ExerciseKind::Better => moves.push(point.best_line.first()?),
        // From the opponent's side, after the move the player played.
        ExerciseKind::Answer => {
            moves.push(&point.played);
            moves.push(point.answer_line.first()?);
        }
    }
    let in_game = PlayedInGame {
        kind,
        side: Side::to_move(&scene.before),
        san: scene.played.san,
        move_number: point.move_number,
        day: day(stored.ended_at, zone),
        turning_point: stored.id,
        before: match kind {
            ExerciseKind::Better => vec![],
            ExerciseKind::Answer => vec![point.played.clone()],
        },
    };
    Exercise::from_game(stored.id.to_string(), &point.start, &moves, in_game)
}

/// How a chance of winning is put into words.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Outlook {
    Winning,
    Better,
    Even,
    Worse,
    Losing,
}

impl Outlook {
    fn of(chance: i32) -> Self {
        match chance {
            80.. => Self::Winning,
            60.. => Self::Better,
            40.. => Self::Even,
            20.. => Self::Worse,
            _ => Self::Losing,
        }
    }
}

/// A Turning Point as the UI shows it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurningPointView {
    pub id: i64,
    /// The day the game ended where the player is, such as `2026-12-27`.
    pub day: String,
    /// The Side the player had.
    pub side: Side,
    /// As players number moves.
    pub move_number: u32,
    /// Whether it is a chance the player missed. If not, the move cost something.
    pub missed: bool,
    /// `None` when the rules of chess cannot tell what was there.
    pub gain: Option<Gain>,
    /// Before the player's move, with the opponent's last move.
    pub position: Position,
    /// The same in FEN, as `play_on` takes it.
    pub play_on_from: String,
    /// The move the player played.
    pub played: PlayedMove,
    /// The same, written as `e2e4`.
    pub played_uci: String,
    /// The opponent's best answer to it. `None` if the move ended the game.
    pub answer: Option<PlayedMove>,
    /// The move the Engine prefers.
    pub best: PlayedMove,
    /// The same, written as `e2e4`.
    pub best_uci: String,
    /// The player's chance with the best move.
    pub before: Outlook,
    /// The same after the move they played.
    pub after: Outlook,
}

impl TurningPointView {
    /// `None` if what is stored is not legal.
    pub(crate) fn new(stored: &StoredTurningPoint, zone: &TimeZone) -> Option<Self> {
        let point = &stored.point;
        let scene = Scene::read(point)?;
        // The first move of a line, if it is legal.
        let first = |board: &Board, line: &[String]| {
            let (played, _) = play_uci(board, line.first()?)?;
            Some(describe(board, played))
        };
        Some(Self {
            id: stored.id,
            day: day(stored.ended_at, zone),
            side: Side::to_move(&scene.before),
            move_number: point.move_number,
            missed: point.missed,
            gain: point.gain,
            position: Position::new(&scene.before, scene.opponent_move),
            play_on_from: scene.before.to_string(),
            answer: first(&scene.after, &point.answer_line),
            best: first(&scene.before, &point.best_line)?,
            played: scene.played,
            played_uci: point.played.clone(),
            best_uci: point.best_line.first()?.clone(),
            before: Outlook::of(point.chance_before),
            after: Outlook::of(point.chance_after),
        })
    }
}

/// What a move the player tries at a Turning Point is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    /// The move they played in the game.
    Played,
    /// The move the Engine prefers.
    Best,
    /// Another move that leaves a much lower chance than the best one.
    Costs,
    /// Another move that does not.
    Holds,
}

impl Verdict {
    /// Of a move that is neither of the two that are stored, by the player's
    /// chance after it. The line is the one for a Turning Point.
    fn of(chance_before: i32, chance_after: f64) -> Self {
        if f64::from(chance_before) - chance_after >= THRESHOLD {
            Self::Costs
        } else {
            Self::Holds
        }
    }
}

/// Where the judgement of a position comes from, or why there is none.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Judging {
    /// What is stored with the Turning Point, or the rules where the game is
    /// over.
    Stored,
    Engine,
    /// The Engine is not on the computer.
    NoEngine,
    /// The Engine is in use, or gave up.
    Busy,
    /// Nobody asked for one, as when the player plays on after an Exercise.
    NotAsked,
}

/// A move as the board shows it, and as it is written to try it: `e2e4`,
/// `e1g1` for castling, and `e7e8q` for a pawn that becomes a queen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExploredMove {
    #[serde(rename = "move")]
    pub shown: PlayedMove,
    pub uci: String,
}

impl ExploredMove {
    /// `board` is the position before the legal move.
    pub(crate) fn new(board: &Board, played: Move) -> Self {
        Self {
            shown: describe(board, played),
            uci: util::display_uci_move(board, played).to_string(),
        }
    }

    /// `None` if the move is not legal.
    pub(crate) fn read(board: &Board, uci: &str) -> Option<Self> {
        play_uci(board, uci).map(|(played, _)| Self::new(board, played))
    }
}

/// A move that was tried, with the position after it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExploredStep {
    #[serde(rename = "move")]
    pub shown: PlayedMove,
    pub uci: String,
    pub position: Position,
}

/// Where the player has come by trying moves from a Turning Point, or from
/// another position with `play_on`, as the UI shows it. Nothing of it is stored.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Explored {
    /// The moves tried, for both sides in turn.
    pub steps: Vec<ExploredStep>,
    /// Who is to move after them.
    pub turn: Side,
    /// Empty when the game is over.
    pub legal_moves: Vec<SquareMove>,
    /// By mate, stalemate or a draw by the rules.
    pub ended: bool,
    /// White's chance of winning, from 0 to 100. `None` when the position is
    /// not judged.
    pub white: Option<i32>,
    /// The Engine's score for White. `None` when the position is not judged,
    /// when the game is over, and when the Turning Point was stored before
    /// scores were kept.
    pub score: Option<Score>,
    /// The Engine's move. `None` when the position is not judged, or the game
    /// is over.
    pub next: Option<ExploredMove>,
    /// What the first move is, while it is the only one. `None` when that
    /// takes a judgement and there is none.
    pub verdict: Option<Verdict>,
    pub judging: Judging,
}

impl Explored {
    /// The same with the Engine's judgement of the position that waited for
    /// it. Only the best of its lines is used. With none, it gave up.
    pub fn judged(self, unjudged: &Unjudged, lines: &[JudgedLine]) -> Self {
        let Some(best) = lines.first() else {
            return Self {
                judging: Judging::Busy,
                ..self
            };
        };
        let board = &unjudged.board;
        let chance = best.score.chance();
        // The opponent is to move after the one move, so the chance is theirs.
        let verdict = |before| Verdict::of(before, 100.0 - chance);
        Self {
            white: Some(for_white(chance, board.side_to_move())),
            score: Some(best.score.for_white(board.side_to_move())),
            // The Engine is another program, so what it says is checked.
            next: best
                .moves
                .first()
                .and_then(|uci| ExploredMove::read(board, uci)),
            verdict: self.verdict.or(unjudged.chance_before.map(verdict)),
            judging: Judging::Engine,
            ..self
        }
    }

    /// The same with the Engine's judgement, or with why there is none.
    pub fn with_judgement(
        self,
        unjudged: &Unjudged,
        judged: Result<Vec<JudgedLine>, Judging>,
    ) -> Self {
        match judged {
            Ok(lines) => self.judged(unjudged, &lines),
            Err(judging) => Self { judging, ..self },
        }
    }
}

/// A position the player has come to by trying moves that only the Engine can
/// judge: neither what is stored nor the rules tell.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unjudged {
    pub(crate) board: Board,
    /// The player's chance with the best move, when what the one move tried is
    /// waits for the judgement.
    pub(crate) chance_before: Option<i32>,
}

impl Unjudged {
    /// The position for the Engine, in FEN.
    pub fn position(&self) -> String {
        self.board.to_string()
    }
}

/// White's chance of winning, from the chance of `side`.
pub(crate) fn for_white(chance: f64, side: Color) -> i32 {
    let chance = match side {
        Color::White => chance,
        Color::Black => 100.0 - chance,
    };
    chance.round() as i32
}

/// Where the player comes by trying `moves` from the position before their
/// move at a Turning Point, for both sides in turn, and what is left for the
/// Engine to judge. Along the two lines that are stored, nothing is. `None` if
/// a move is not legal.
pub(crate) fn explore(
    point: &TurningPoint,
    moves: &[String],
) -> Option<(Explored, Option<Unjudged>)> {
    let scene = Scene::read(point)?;
    let player = scene.before.side_to_move();
    let (steps, board) = try_moves(scene.before, moves)?;
    let tried: Vec<_> = steps.iter().map(|step| step.uci.clone()).collect();
    let played = iter::once(&point.played).chain(&point.answer_line);
    let played: Vec<_> = played.cloned().collect();
    // The best line first: with no move tried, both go on from here. The
    // judgement of the line played is of the position after its first move.
    let stored = [
        (&point.best_line, 0, point.chance_before, point.score_before),
        (&played, 1, point.chance_after, point.score_after),
    ];
    let mut stored = stored.into_iter();
    let stored = stored.find(|(line, ..)| line.starts_with(&tried));
    // A stored line that has no more moves says nothing about the next.
    let stored = stored.and_then(|(line, judged_after, chance, score)| {
        let next = ExploredMove::read(&board, line.get(tried.len())?)?;
        let score = score.map(|score| {
            // The score is the player's, so a mate above 0 is theirs to
            // give. They made the even moves of those tried.
            let is_players = matches!(score, Score::Mate(1..));
            let since = judged_after..tried.len();
            let made = since.filter(|moves| (moves % 2 == 0) == is_players);
            score.nearer(made.count()).for_white(player)
        });
        Some((chance, score, next))
    });
    let at_end = chance_at_end(&board);
    let (white, score, next) = match (at_end, stored) {
        (Some(chance), _) => (Some(for_white(chance, board.side_to_move())), None, None),
        (None, Some((chance, score, next))) => {
            (Some(for_white(chance.into(), player)), score, Some(next))
        }
        (None, None) => (None, None, None),
    };
    let verdict = match &tried[..] {
        [only] if *only == point.played => Some(Verdict::Played),
        [only] if point.best_line.first() == Some(only) => Some(Verdict::Best),
        // The opponent is the one to move, so the chance is theirs.
        [_] => at_end.map(|chance| Verdict::of(point.chance_before, 100.0 - chance)),
        _ => None,
    };
    let explored = Explored {
        steps,
        turn: Side::to_move(&board),
        legal_moves: moves_left(&board),
        ended: at_end.is_some(),
        white,
        score,
        next,
        verdict,
        // The Trainer has no Engine. Whoever has one fills it in.
        judging: match white {
            Some(_) => Judging::Stored,
            None => Judging::NoEngine,
        },
    };
    let unjudged = white.is_none().then(|| Unjudged {
        chance_before: (tried.len() == 1 && verdict.is_none()).then_some(point.chance_before),
        board,
    });
    Some((explored, unjudged))
}

/// Something that returns in the player's games, and what to train for it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Advice {
    pub gain: Gain,
    /// Whether the player missed it. If not, they allowed it.
    pub missed: bool,
    /// The games it was in.
    pub games: usize,
    /// The games it was looked for in: those that ended last.
    pub of_games: usize,
    pub train: Motif,
}

/// What returns in the games that ended last, the most frequent first. Never
/// two with the same Motif to train. `games` are the ids of the games to go by,
/// the newest first.
pub(crate) fn advice(games: &[i64], stored: &[StoredTurningPoint]) -> Vec<Advice> {
    let games = &games[..games.len().min(GAMES_FOR_ADVICE)];
    let mut found: BTreeMap<(Gain, bool), BTreeSet<i64>> = BTreeMap::new();
    for it in stored {
        if let Some(gain) = it.point.gain
            && games.contains(&it.game_id)
        {
            let in_games = found.entry((gain, it.point.missed)).or_default();
            in_games.insert(it.game_id);
        }
    }
    let mut found: Vec<_> = found.into_iter().collect();
    // The sort is stable, so equal ones keep the same order every time.
    found.sort_by_key(|(_, in_games)| Reverse(in_games.len()));
    let mut advice: Vec<Advice> = vec![];
    for ((gain, missed), in_games) in found {
        let train = gain.train(missed);
        if in_games.len() >= FEWEST_GAMES
            && advice.len() < MOST_ADVICE
            && advice.iter().all(|it| it.train != train)
        {
            advice.push(Advice {
                gain,
                missed,
                games: in_games.len(),
                of_games: games.len(),
                train,
            });
        }
    }
    advice
}

/// What the page with Turning Points shows.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TurningPointsScreen {
    /// Which games the player has chosen. All else here is about those.
    pub selection: Selection,
    /// The earliest month a ticked Account has a game in, as far as it is
    /// known, written `2024-03`.
    pub first_month: Option<String>,
    /// The month it is where the player is.
    pub this_month: String,
    /// The games that are gone through.
    pub games: usize,
    /// The day the first of them ended, such as `2026-12-03`.
    pub first_day: Option<String>,
    /// The day the last of them ended.
    pub last_day: Option<String>,
    /// At most three.
    pub advice: Vec<Advice>,
    /// Those of the newest game first.
    // shortcut: all of them are sent, send them in parts when players have thousands.
    pub turning_points: Vec<TurningPointView>,
    /// Whether those with no `gain` are shown at once. If not, the player
    /// asks for them.
    pub shows_unnamed: bool,
    /// The Exercises made from the Turning Points.
    pub exercises: MotifSummary,
}
