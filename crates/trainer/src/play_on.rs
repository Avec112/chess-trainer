//! Trying moves from any position, for both sides in turn. Nothing of it is
//! stored.

use cozy_chess::{Board, GameStatus};

use crate::{
    Explored, ExploredStep, Judging, Position, Side, SquareMove, Unjudged,
    position::{legal_moves, play_uci},
    turning_point::{ExploredMove, chance_at_end, for_white},
};

/// Where the player comes by playing `moves` from `start`, which is in FEN. The
/// moves are written as `e2e4`, and a pawn that reaches the last rank becomes a
/// queen unless the move says otherwise. With it comes what is left for the
/// Engine to judge: nothing when the game is over. `None` if the position or a
/// move is not legal.
pub fn play_on(start: &str, moves: &[String]) -> Option<(Explored, Option<Unjudged>)> {
    let (steps, board) = try_moves(Board::from_fen(start, false).ok()?, moves)?;
    let at_end = chance_at_end(&board);
    let explored = Explored {
        steps,
        turn: Side::to_move(&board),
        legal_moves: moves_left(&board),
        ended: at_end.is_some(),
        white: at_end.map(|chance| for_white(chance, board.side_to_move())),
        score: None,
        next: None,
        verdict: None,
        judging: match at_end {
            Some(_) => Judging::Stored,
            None => Judging::NotAsked,
        },
    };
    let unjudged = at_end.is_none().then_some(Unjudged {
        board,
        chance_before: None,
    });
    Some((explored, unjudged))
}

/// Each move with the position after it, and the board after them all. `None`
/// if a move is not legal.
pub(crate) fn try_moves(mut board: Board, moves: &[String]) -> Option<(Vec<ExploredStep>, Board)> {
    let mut steps = vec![];
    for uci in moves {
        // The board in the UI does not say what a pawn becomes.
        let (played, after) =
            play_uci(&board, uci).or_else(|| play_uci(&board, &format!("{uci}q")))?;
        let ExploredMove { shown, uci } = ExploredMove::new(&board, played);
        steps.push(ExploredStep {
            position: Position::new(&after, Some(shown.clone())),
            shown,
            uci,
        });
        board = after;
    }
    Some((steps, board))
}

/// The legal moves, unless the game is over. A game that is drawn after fifty
/// moves has some all the same.
pub(crate) fn moves_left(board: &Board) -> Vec<SquareMove> {
    if board.status() != GameStatus::Ongoing {
        return vec![];
    }
    let legal = legal_moves(board).into_iter();
    legal.map(|(squares, _)| squares).collect()
}

/// The position as `play_on` takes it. `None` if the game is over.
pub(crate) fn play_on_from(board: &Board) -> Option<String> {
    (board.status() == GameStatus::Ongoing).then(|| board.to_string())
}
