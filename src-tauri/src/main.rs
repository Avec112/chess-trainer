// Do not open a console window next to the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod accounts;
mod check_times;
mod chess_com;
mod engine;
mod games;
mod maia;
mod packs;
mod play_on;
mod region;
mod sites;
mod stockfish;
mod turning_points;
mod updates;

use std::{
    fmt::Display,
    hash::{BuildHasher, RandomState},
    sync::Mutex,
};

use serde::Serialize;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_opener::OpenerExt;
use trainer::{
    AgainstE4, Amount, Environment, Example, Exchange, ExchangeTask, ExerciseResult, ExerciseView,
    ExercisesScreen, FromGames, Guide, Level, Look, Motif, MoveNode, MoveResult, Opening,
    OpeningSummary, PlacedPiece, Relation, SearchResult, SessionView, Side, SquareMove,
    StartScreen, Trainer, TrainerError,
};

/// The Trainer, or the reason it could not be opened.
type SharedTrainer<'a> = State<'a, Mutex<Result<Trainer, Failure>>>;

/// The pages that the texts in the UI link to. It cannot open any others, except
/// those of an Opening.
const PAGES: [&str; 15] = [
    "https://www.gutenberg.org/ebooks/33870",
    "https://www.chess.com/article/view/the-principles-of-the-opening",
    "https://www.chess.com/article/view/chess-endgames",
    "https://www.chess.com/terms/chess-piece-value",
    "https://github.com/Avec112/chess-trainer",
    "https://github.com/Avec112/chess-trainer/blob/main/docs/research/2027-01-01-measured-opponent.md",
    "https://chessgoals.com/rating-comparison/",
    "https://github.com/lichess-org/chess-openings",
    "https://database.lichess.org/",
    "https://database.lichess.org/#puzzles",
    "https://polyformproject.org/licenses/noncommercial/1.0.0",
    "https://stockfishchess.org/",
    "https://github.com/official-stockfish/Stockfish",
    "https://maiachess.com/",
    "https://huggingface.co/UofTCSSLab/Maia3-5M",
];

/// Why an action failed. The UI turns this into text for the player.
#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
enum Failure {
    NewerProgress,
    Progress,
    Other,
}

impl From<TrainerError> for Failure {
    fn from(error: TrainerError) -> Self {
        eprintln!("{error}");
        match error {
            TrainerError::NewerProgress => Self::NewerProgress,
            TrainerError::Database(_) | TrainerError::Folder(_) => Self::Progress,
            _ => Self::Other,
        }
    }
}

/// Logs an error that the player can do nothing about.
fn logged_failure(error: impl Display) -> Failure {
    eprintln!("{error}");
    Failure::Other
}

fn open_in_browser(app: &AppHandle, address: &str) -> Result<(), Failure> {
    app.opener()
        .open_url(address, None::<&str>)
        .map_err(logged_failure)
}

/// The file with the player's progress. While developing, it is another one: a
/// newer database cannot be read by the app that is installed on the computer.
fn database_name(is_dev: bool) -> &'static str {
    if is_dev {
        "progress-dev.sqlite"
    } else {
        "progress.sqlite"
    }
}

/// Runs one action on the Trainer.
fn with_trainer<T>(
    trainer: &Mutex<Result<Trainer, Failure>>,
    action: impl FnOnce(&mut Trainer) -> Result<T, TrainerError>,
) -> Result<T, Failure> {
    let mut trainer = trainer.lock().map_err(|_| Failure::Other)?;
    let trainer = trainer.as_mut().map_err(|failure| *failure)?;
    Ok(action(trainer)?)
}

#[tauri::command]
fn openings(trainer: SharedTrainer) -> Result<Vec<OpeningSummary>, Failure> {
    with_trainer(&trainer, |trainer| trainer.openings())
}

#[tauri::command]
fn search(trainer: SharedTrainer, query: &str) -> Result<Vec<SearchResult>, Failure> {
    with_trainer(&trainer, |trainer| Ok(trainer.search(query)))
}

#[tauri::command]
fn opening(trainer: SharedTrainer, id: &str) -> Result<Option<Opening>, Failure> {
    with_trainer(&trainer, |trainer| Ok(trainer.opening(id).cloned()))
}

#[tauri::command]
fn guide(trainer: SharedTrainer, opening_id: &str) -> Result<Guide, Failure> {
    with_trainer(&trainer, |trainer| trainer.guide(opening_id))
}

#[tauri::command]
fn opening_tree(trainer: SharedTrainer, side: Side) -> Result<Vec<MoveNode>, Failure> {
    with_trainer(&trainer, |trainer| Ok(trainer.opening_tree(side)))
}

/// Opens a page about an Opening in the player's browser. The UI cannot open
/// any other pages than those the Opening links to.
#[tauri::command]
fn open_page(
    app: AppHandle,
    trainer: SharedTrainer,
    opening_id: &str,
    address: &str,
) -> Result<(), Failure> {
    let is_linked = with_trainer(&trainer, |trainer| match trainer.opening(opening_id) {
        Some(opening) => Ok(opening.pages().any(|page| page == address)),
        None => Err(TrainerError::UnknownOpening(opening_id.to_owned())),
    })?;
    if !is_linked {
        return Err(logged_failure(format!(
            "{opening_id} has no link to {address}"
        )));
    }
    open_in_browser(&app, address)
}

/// Opens a page that a text in the UI links to in the player's browser.
#[tauri::command]
fn open_text_page(app: AppHandle, address: &str) -> Result<(), Failure> {
    if !PAGES.contains(&address) {
        return Err(logged_failure(format!(
            "not a page in the texts: {address}"
        )));
    }
    open_in_browser(&app, address)
}

#[tauri::command]
fn start_screen(trainer: SharedTrainer) -> Result<StartScreen, Failure> {
    with_trainer(&trainer, |trainer| trainer.start_screen())
}

#[tauri::command]
fn sound_on(trainer: SharedTrainer) -> Result<bool, Failure> {
    with_trainer(&trainer, |trainer| trainer.sound_on())
}

#[tauri::command]
fn set_sound_on(trainer: SharedTrainer, on: bool) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_sound_on(on))
}

#[tauri::command]
fn look(trainer: SharedTrainer) -> Result<Look, Failure> {
    with_trainer(&trainer, |trainer| trainer.look())
}

#[tauri::command]
fn set_look(trainer: SharedTrainer, look: Look) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_look(&look))
}

#[tauri::command]
fn chosen_region(trainer: SharedTrainer) -> Result<String, Failure> {
    with_trainer(&trainer, |trainer| trainer.chosen_region())
}

#[tauri::command]
fn set_chosen_region(trainer: SharedTrainer, region: &str) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_chosen_region(region))
}

#[tauri::command]
fn news_read(trainer: SharedTrainer) -> Result<String, Failure> {
    with_trainer(&trainer, |trainer| trainer.news_read())
}

#[tauri::command]
fn set_news_read(trainer: SharedTrainer, version: &str) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_news_read(version))
}

#[tauri::command]
fn update_checks_on(trainer: SharedTrainer) -> Result<bool, Failure> {
    with_trainer(&trainer, |trainer| trainer.update_checks_on())
}

#[tauri::command]
fn set_update_checks_on(trainer: SharedTrainer, on: bool) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_update_checks_on(on))
}

#[tauri::command]
fn level(trainer: SharedTrainer) -> Result<Level, Failure> {
    with_trainer(&trainer, |trainer| trainer.level())
}

#[tauri::command]
fn set_level(trainer: SharedTrainer, level: Level) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_level(level))
}

#[tauri::command]
fn amount(trainer: SharedTrainer) -> Result<Amount, Failure> {
    with_trainer(&trainer, |trainer| trainer.amount())
}

#[tauri::command]
fn set_amount(trainer: SharedTrainer, amount: Amount) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_amount(amount))
}

#[tauri::command]
fn against_e4(trainer: SharedTrainer) -> Result<AgainstE4, Failure> {
    with_trainer(&trainer, |trainer| trainer.against_e4())
}

#[tauri::command]
fn set_against_e4(trainer: SharedTrainer, opening: AgainstE4) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_against_e4(opening))
}

#[tauri::command]
fn reset_progress(trainer: SharedTrainer) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.reset_progress())
}

#[tauri::command]
fn start_learning(trainer: SharedTrainer, line_id: &str) -> Result<SessionView, Failure> {
    with_trainer(&trainer, |trainer| trainer.start_learning(line_id))
}

#[tauri::command]
fn start_practice(trainer: SharedTrainer, line_id: &str) -> Result<SessionView, Failure> {
    with_trainer(&trainer, |trainer| trainer.start_practice(line_id))
}

#[tauri::command]
fn start_opening_practice(
    trainer: SharedTrainer,
    opening_id: &str,
) -> Result<SessionView, Failure> {
    with_trainer(&trainer, |trainer| {
        trainer.start_opening_practice(opening_id)
    })
}

#[tauri::command]
fn start_due_practice(trainer: SharedTrainer) -> Result<Option<SessionView>, Failure> {
    with_trainer(&trainer, |trainer| trainer.start_due_practice())
}

#[tauri::command]
fn next_due_line(trainer: SharedTrainer) -> Result<Option<SessionView>, Failure> {
    with_trainer(&trainer, |trainer| trainer.next_due_line())
}

#[tauri::command]
fn start_snapshots(
    trainer: SharedTrainer,
    opening_id: Option<&str>,
) -> Result<Option<SessionView>, Failure> {
    with_trainer(&trainer, |trainer| trainer.start_snapshots(opening_id))
}

#[tauri::command]
fn next_snapshot(trainer: SharedTrainer) -> Result<Option<SessionView>, Failure> {
    with_trainer(&trainer, |trainer| trainer.next_snapshot())
}

#[tauri::command]
fn from_games(trainer: SharedTrainer, opening_id: &str) -> Result<FromGames, Failure> {
    with_trainer(&trainer, |trainer| trainer.from_games(opening_id))
}

#[tauri::command]
fn start_snapshots_from_games(
    trainer: SharedTrainer,
    opening_id: &str,
) -> Result<Option<SessionView>, Failure> {
    with_trainer(&trainer, |trainer| {
        trainer.start_snapshots_from_games(opening_id)
    })
}

#[tauri::command]
fn play_snapshot_move(
    trainer: SharedTrainer,
    from: &str,
    to: &str,
    millis: u32,
) -> Result<MoveResult, Failure> {
    with_trainer(&trainer, |trainer| {
        trainer.play_snapshot_move(from, to, millis)
    })
}

#[tauri::command]
fn exercises_screen(trainer: SharedTrainer) -> Result<ExercisesScreen, Failure> {
    with_trainer(&trainer, |trainer| trainer.exercises_screen())
}

#[tauri::command]
fn examples(trainer: SharedTrainer, motif: Motif) -> Result<Vec<Example>, Failure> {
    with_trainer(&trainer, |trainer| {
        Ok(trainer.examples(motif).into_iter().cloned().collect())
    })
}

/// What each of the pieces attacks and defends, or would after a move. `None` if
/// they or the move make no sense.
#[tauri::command]
fn relations(pieces: Vec<PlacedPiece>, after: Option<SquareMove>) -> Option<Vec<Relation>> {
    trainer::relations(&pieces, after.as_ref())
}

/// The captures on `square` when the pieces take in this order, with what the
/// player wins. They take first if they attack. `None` if the pieces cannot.
#[tauri::command]
fn exchange_in_order(
    fen: String,
    square: String,
    order: Vec<String>,
    attacks: bool,
) -> Option<Exchange> {
    let exchange = trainer::exchange_in_order(&fen, &square, &order)?;
    Some(if attacks {
        exchange
    } else {
        exchange.for_defender()
    })
}

#[tauri::command]
fn trade_tasks(trainer: SharedTrainer) -> Result<Vec<ExchangeTask>, Failure> {
    with_trainer(&trainer, |trainer| Ok(trainer.trade_tasks()))
}

#[tauri::command]
fn exchange_tasks(trainer: SharedTrainer) -> Result<Vec<ExchangeTask>, Failure> {
    with_trainer(&trainer, |trainer| Ok(trainer.exchange_tasks()))
}

#[tauri::command]
fn start_exercises(
    trainer: SharedTrainer,
    motif: Option<Motif>,
) -> Result<Option<ExerciseView>, Failure> {
    with_trainer(&trainer, |trainer| trainer.start_exercises(motif))
}

#[tauri::command]
fn start_due_exercises(trainer: SharedTrainer) -> Result<Option<ExerciseView>, Failure> {
    with_trainer(&trainer, |trainer| trainer.start_due_exercises())
}

#[tauri::command]
fn next_exercise(trainer: SharedTrainer) -> Result<Option<ExerciseView>, Failure> {
    with_trainer(&trainer, |trainer| trainer.next_exercise())
}

#[tauri::command]
fn play_exercise_move(
    trainer: SharedTrainer,
    from: &str,
    to: &str,
    millis: u32,
) -> Result<ExerciseResult, Failure> {
    with_trainer(&trainer, |trainer| {
        trainer.play_exercise_move(from, to, millis)
    })
}

#[tauri::command]
fn show_exercise_move(trainer: SharedTrainer, millis: u32) -> Result<ExerciseView, Failure> {
    with_trainer(&trainer, |trainer| trainer.show_exercise_move(millis))
}

#[tauri::command]
fn play_exercise_reply(trainer: SharedTrainer) -> Result<ExerciseView, Failure> {
    with_trainer(&trainer, |trainer| trainer.play_exercise_reply())
}

#[tauri::command]
fn play_move(trainer: SharedTrainer, from: &str, to: &str) -> Result<MoveResult, Failure> {
    with_trainer(&trainer, |trainer| trainer.play_move(from, to))
}

#[tauri::command]
fn play_opponent_move(trainer: SharedTrainer) -> Result<SessionView, Failure> {
    with_trainer(&trainer, |trainer| trainer.play_opponent_move())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(games::GameSearch::default())
        .manage(sites::Sites::default())
        .manage(stockfish::EngineUse::default())
        .manage(engine::KeptEngine::default())
        .manage(maia::MaiaUse::default())
        .manage(maia::KeptMaia::default())
        .manage(updates::Updates::default())
        .setup(|app| {
            let package = app.package_info();
            let title = format!("{} {}", package.name, package.version);
            for window in app.webview_windows().values() {
                window.set_title(&title)?;
            }

            let environment = Environment {
                clock: Box::new(jiff::Zoned::now),
                // The standard library seeds each RandomState randomly.
                seed: RandomState::new().hash_one(0),
                database: app
                    .path()
                    .app_data_dir()?
                    .join(database_name(tauri::is_dev())),
            };
            // The window opens even if this fails, so the player can be told why.
            app.manage(Mutex::new(
                Trainer::open(environment).map_err(Failure::from),
            ));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            openings,
            search,
            opening,
            guide,
            opening_tree,
            open_page,
            open_text_page,
            start_screen,
            sound_on,
            set_sound_on,
            look,
            set_look,
            chosen_region,
            set_chosen_region,
            news_read,
            set_news_read,
            update_checks_on,
            set_update_checks_on,
            level,
            set_level,
            amount,
            set_amount,
            against_e4,
            set_against_e4,
            accounts::accounts,
            accounts::add_account,
            accounts::remove_account,
            accounts::set_kept_up_to_date,
            accounts::check_question,
            accounts::answer_check_question,
            accounts::find_level,
            games::your_games,
            games::check_games,
            games::fetch_older_games,
            games::check_account,
            games::dashboard,
            games::set_shown,
            games::focus,
            games::choose_focus,
            games::turn_down,
            games::forget_focus,
            games::set_planned_days,
            games::cancel_fetching,
            region::system_region,
            reset_progress,
            start_learning,
            start_practice,
            start_opening_practice,
            start_due_practice,
            next_due_line,
            start_snapshots,
            from_games,
            start_snapshots_from_games,
            next_snapshot,
            play_snapshot_move,
            exercises_screen,
            examples,
            relations,
            trade_tasks,
            exchange_in_order,
            exchange_tasks,
            packs::fetch_pack,
            stockfish::engine,
            stockfish::set_engine_cores,
            stockfish::fetch_engine,
            stockfish::remove_engine,
            maia::maia,
            maia::fetch_maia,
            maia::remove_maia,
            turning_points::turning_points,
            turning_points::set_selection,
            turning_points::go_through_games,
            turning_points::cancel_going_through,
            turning_points::explore_turning_point,
            turning_points::quit_engine,
            start_exercises,
            start_due_exercises,
            next_exercise,
            play_exercise_move,
            play_exercise_reply,
            show_exercise_move,
            play_move,
            play_opponent_move,
            play_on::play_on,
            play_on::opponent_moves,
            play_on::play_on_help,
            play_on::set_play_on_help,
            updates::check_for_update,
            updates::install_update,
            updates::open_download_page,
        ])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_page_in_the_texts_can_be_opened() {
        let texts = include_str!("../../src/lib/text.ts");
        let pages: Vec<_> = texts
            .split('"')
            .filter(|text| text.starts_with("https://"))
            .collect();
        for page in &pages {
            assert!(PAGES.contains(page), "{page}");
        }
        // And no others. The texts may link to a page more than once.
        for page in PAGES {
            assert!(pages.contains(&page), "{page} is not in the texts");
        }
    }

    #[test]
    fn development_leaves_the_progress_of_the_installed_app_alone() {
        assert_eq!(database_name(false), "progress.sqlite");
        assert_ne!(database_name(true), database_name(false));
    }
}
