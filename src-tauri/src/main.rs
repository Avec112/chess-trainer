// Do not open a console window next to the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod check_times;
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
    Environment, Guide, Level, MoveResult, Opening, OpeningSummary, SessionView, StartScreen,
    Trainer, TrainerError,
};

/// The Trainer, or the reason it could not be opened.
type SharedTrainer<'a> = State<'a, Mutex<Result<Trainer, Failure>>>;

/// The pages of those the app gives credit to. The UI shows the same addresses
/// and cannot open any others.
const CREDIT_PAGES: [&str; 4] = [
    "https://creativecommons.org/licenses/by-nc-sa/4.0/",
    "https://github.com/lichess-org/chess-openings",
    "https://database.lichess.org/",
    "https://polyformproject.org/licenses/noncommercial/1.0.0",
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

/// Runs one action on the Trainer.
fn with_trainer<T>(
    trainer: &SharedTrainer,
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
fn opening(trainer: SharedTrainer, id: &str) -> Result<Option<Opening>, Failure> {
    with_trainer(&trainer, |trainer| Ok(trainer.opening(id).cloned()))
}

#[tauri::command]
fn guide(trainer: SharedTrainer, opening_id: &str) -> Result<Guide, Failure> {
    with_trainer(&trainer, |trainer| trainer.guide(opening_id))
}

/// Opens the article about an Opening in the player's browser. The UI cannot
/// choose the address, only the Opening.
#[tauri::command]
fn open_article(app: AppHandle, trainer: SharedTrainer, opening_id: &str) -> Result<(), Failure> {
    let article = with_trainer(&trainer, |trainer| match trainer.opening(opening_id) {
        Some(opening) => Ok(opening.article.clone()),
        None => Err(TrainerError::UnknownOpening(opening_id.to_owned())),
    })?;
    open_in_browser(&app, &article)
}

/// Opens one of the credit pages in the player's browser.
#[tauri::command]
fn open_credit_page(app: AppHandle, address: &str) -> Result<(), Failure> {
    if !CREDIT_PAGES.contains(&address) {
        return Err(logged_failure(format!("not a credit page: {address}")));
    }
    open_in_browser(&app, address)
}

#[tauri::command]
fn learned_lines(trainer: SharedTrainer) -> Result<Vec<String>, Failure> {
    with_trainer(&trainer, |trainer| trainer.learned_lines())
}

#[tauri::command]
fn due_lines(trainer: SharedTrainer) -> Result<Vec<String>, Failure> {
    with_trainer(&trainer, |trainer| trainer.due_lines())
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
        .manage(updates::Updates::default())
        .setup(|app| {
            let package = app.package_info();
            let title = format!("{} {}", package.name, package.version);
            for window in app.webview_windows().values() {
                window.set_title(&title)?;
            }

            let environment = Environment {
                clock: Box::new(|| jiff::Zoned::now().date()),
                // The standard library seeds each RandomState randomly.
                seed: RandomState::new().hash_one(0),
                database: app.path().app_data_dir()?.join("progress.sqlite"),
            };
            // The window opens even if this fails, so the player can be told why.
            app.manage(Mutex::new(
                Trainer::open(environment).map_err(Failure::from),
            ));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            openings,
            opening,
            guide,
            open_article,
            open_credit_page,
            learned_lines,
            due_lines,
            start_screen,
            sound_on,
            set_sound_on,
            update_checks_on,
            set_update_checks_on,
            level,
            set_level,
            reset_progress,
            start_learning,
            start_practice,
            start_opening_practice,
            start_due_practice,
            next_due_line,
            play_move,
            play_opponent_move,
            updates::check_for_update,
            updates::install_update,
            updates::open_download_page,
        ])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
