// Do not open a console window next to the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{
    hash::{BuildHasher, RandomState},
    sync::Mutex,
};

use tauri::{Manager, State};
use trainer::{Environment, LearnView, MoveResult, Opening, OpeningSummary, Trainer, TrainerError};

type SharedTrainer<'a> = State<'a, Mutex<Trainer>>;

/// Runs one action on the Trainer and passes any error on to the UI as text.
fn with_trainer<T>(
    trainer: &SharedTrainer,
    action: impl FnOnce(&mut Trainer) -> Result<T, TrainerError>,
) -> Result<T, String> {
    let mut trainer = trainer.lock().map_err(|error| error.to_string())?;
    action(&mut trainer).map_err(|error| error.to_string())
}

#[tauri::command]
fn openings(trainer: SharedTrainer) -> Result<Vec<OpeningSummary>, String> {
    with_trainer(&trainer, |trainer| trainer.openings())
}

#[tauri::command]
fn opening(trainer: SharedTrainer, id: &str) -> Result<Option<Opening>, String> {
    with_trainer(&trainer, |trainer| Ok(trainer.opening(id).cloned()))
}

#[tauri::command]
fn learned_lines(trainer: SharedTrainer) -> Result<Vec<String>, String> {
    with_trainer(&trainer, |trainer| trainer.learned_lines())
}

#[tauri::command]
fn start_learning(trainer: SharedTrainer, line_id: &str) -> Result<LearnView, String> {
    with_trainer(&trainer, |trainer| trainer.start_learning(line_id))
}

#[tauri::command]
fn play_move(trainer: SharedTrainer, from: &str, to: &str) -> Result<MoveResult, String> {
    with_trainer(&trainer, |trainer| trainer.play_move(from, to))
}

#[tauri::command]
fn play_opponent_move(trainer: SharedTrainer) -> Result<LearnView, String> {
    with_trainer(&trainer, |trainer| trainer.play_opponent_move())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let environment = Environment {
                clock: Box::new(|| jiff::Zoned::now().date()),
                // The standard library seeds each RandomState randomly.
                seed: RandomState::new().hash_one(0),
                database: app.path().app_data_dir()?.join("progress.sqlite"),
            };
            app.manage(Mutex::new(Trainer::open(environment)?));
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            openings,
            opening,
            learned_lines,
            start_learning,
            play_move,
            play_opponent_move,
        ])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
