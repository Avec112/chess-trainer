//! Playing on where a Line, a Snapshot or an Exercise is complete: the Engine
//! judges the position for the bar, and finds the moves that the Trainer chooses
//! the opponent's from. At the player's Level they come from Maia-3 if it is on
//! the computer. Nothing of it is stored.

use serde::Serialize;
use tauri::{AppHandle, State};
use trainer::{Care, Considered, Explored, Judging, PlayOnHelp};

use crate::{
    Failure, SharedTrainer, maia, stockfish::EngineUse, turning_points::judge_unless_in_use,
    with_trainer,
};

/// The moves the opponent considers, or why there are none.
#[derive(Debug, Serialize)]
pub struct OpponentMoves {
    /// `None` unless `judging` is `Judging::Engine`.
    considered: Option<Considered>,
    judging: Judging,
    /// That of the players Maia-3 played like. `None` if it did not choose.
    rating: Option<u32>,
}

impl OpponentMoves {
    fn new(answer: Result<Option<Considered>, Judging>) -> Self {
        match answer {
            Ok(Some(considered)) => Self {
                considered: Some(considered),
                judging: Judging::Engine,
                rating: None,
            },
            // What the Engine said was of no use.
            Ok(None) => Self::new(Err(Judging::Busy)),
            Err(judging) => Self {
                considered: None,
                judging,
                rating: None,
            },
        }
    }
}

/// Plays `moves` from a position in FEN, for both sides in turn. `None` if it or
/// a move is not legal. Without `judges` the Engine is not asked, so the answer
/// comes at once.
#[tauri::command]
pub async fn play_on(
    app: AppHandle,
    engine_use: State<'_, EngineUse>,
    start: String,
    moves: Vec<String>,
    judges: bool,
) -> Result<Option<Explored>, Failure> {
    let (explored, unjudged) = match trainer::play_on(&start, &moves) {
        Some((explored, Some(unjudged))) if judges => (explored, unjudged),
        known => return Ok(known.map(|(explored, _)| explored)),
    };
    let judged = judge_unless_in_use(&app, &engine_use, &unjudged, Care::Careful).await?;
    Ok(Some(explored.with_judgement(&unjudged, judged)))
}

/// What the opponent considers playing after `moves` from a position in FEN, and
/// which of them it plays. `None` if the position or a move is not legal, or the
/// game is over.
#[tauri::command]
pub async fn opponent_moves(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    engine_use: State<'_, EngineUse>,
    start: String,
    moves: Vec<String>,
) -> Result<Option<OpponentMoves>, Failure> {
    let Some((_, Some(unjudged))) = trainer::play_on(&start, &moves) else {
        return Ok(None);
    };
    let rating = with_trainer(&trainer, |trainer| trainer.maia_rating())?;
    if let Some(chances) = maia::chances(&app, unjudged.position(), rating).await? {
        let considered = with_trainer(&trainer, |trainer| {
            Ok(trainer.opponent_moves_like_people(&unjudged, &chances))
        })?;
        if considered.is_some() {
            return Ok(Some(OpponentMoves {
                rating: Some(rating),
                ..OpponentMoves::new(Ok(considered))
            }));
        }
    }
    let answer = match judge_unless_in_use(&app, &engine_use, &unjudged, Care::Shallow).await? {
        Ok(lines) => Ok(with_trainer(&trainer, |trainer| {
            trainer.opponent_moves(&unjudged, &lines)
        })?),
        Err(judging) => Err(judging),
    };
    Ok(Some(OpponentMoves::new(answer)))
}

/// The help the player wants when they play on.
#[tauri::command]
pub fn play_on_help(trainer: SharedTrainer) -> Result<PlayOnHelp, Failure> {
    with_trainer(&trainer, |trainer| trainer.play_on_help())
}

#[tauri::command]
pub fn set_play_on_help(trainer: SharedTrainer, help: PlayOnHelp) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_play_on_help(&help))
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use serde_json::json;
    use trainer::{Environment, JudgedLine, Level, Score, Trainer, Unjudged};

    use super::*;
    use crate::{engine::KeptEngine, turning_points::judge_one};

    fn trainer() -> Trainer {
        let mut trainer = Trainer::open(Environment {
            clock: Box::new(jiff::Zoned::now),
            seed: 1,
            database: ":memory:".into(),
        })
        .unwrap();
        trainer.set_level(Level::Beginner).unwrap();
        trainer
    }

    fn position(fen: &str) -> Unjudged {
        trainer::play_on(fen, &[]).unwrap().1.unwrap()
    }

    #[test]
    fn the_ui_gets_the_opponents_moves_by_the_names_it_knows() {
        let start = position("rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1");
        let line = JudgedLine {
            score: Score::Pawns(30),
            moves: vec!["e2e4".into()],
        };
        let considered = trainer().opponent_moves(&start, &[line]).unwrap();
        let answer = serde_json::to_value(OpponentMoves::new(Ok(considered))).unwrap();
        let e4 = json!({"san": "e4", "from": "e2", "to": "e4", "explanation": ""});
        let expected = json!({
            "considered": {"moves": [{"move": e4, "uci": "e2e4"}], "plays": 0},
            "judging": "engine",
            "rating": null,
        });
        assert_eq!(answer, expected);

        for (answer, judging) in [
            (Err(Judging::NoEngine), "no-engine"),
            (Err(Judging::Busy), "busy"),
            (Ok(None), "busy"),
        ] {
            let answer = serde_json::to_value(OpponentMoves::new(answer)).unwrap();
            assert_eq!(
                answer,
                json!({"considered": null, "judging": judging, "rating": null})
            );
        }
    }

    #[test]
    fn the_ui_gets_the_help_by_the_names_it_knows() {
        let help = json!({
            "complete": {"opponent": "play", "strength": "level", "showsOwn": false},
            "turningPoints": {"opponent": "show", "strength": "best", "showsOwn": false},
        });
        let stored = trainer().play_on_help().unwrap();
        assert_eq!(serde_json::to_value(stored).unwrap(), help);
        assert_eq!(serde_json::from_value::<PlayOnHelp>(help).unwrap(), stored);
    }

    /// Run it by hand:
    /// `STOCKFISH=/path/to/stockfish cargo test -p chess-trainer -- --ignored stockfish_`.
    #[test]
    #[ignore = "needs Stockfish"]
    fn stockfish_does_not_give_a_piece_away() {
        let program = std::env::var("STOCKFISH").expect("STOCKFISH names the program");
        let kept = KeptEngine::default();
        let mut trainer = trainer();
        // White's knight attacks the queen, which has to move.
        let fen = "rnb1kbnr/ppp1pppp/8/3q4/8/2N5/PPPP1PPP/R1BQKBNR b KQkq - 1 3";
        let unjudged = position(fen);
        for _ in 0..20 {
            let asked = judge_one(
                &kept,
                Some(Path::new(&program)),
                &unjudged.position(),
                Care::Shallow,
            );
            let lines = asked.unwrap();
            for _ in 0..10 {
                let considered = trainer.opponent_moves(&unjudged, &lines).unwrap().unwrap();
                let played = &considered.moves[considered.plays].uci;
                assert!(played.starts_with("d5"), "{played}");
                // Where White takes the queen for nothing, or for a pawn.
                assert!(!["d5c4", "d5f3", "d5g2"].contains(&played.as_str()));
            }
        }
    }
}
