// Do not open a console window next to the app on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::hash::{BuildHasher, RandomState};

use tauri::{Manager, State};
use trainer::{Environment, Opening, OpeningSummary, Trainer};

#[tauri::command]
fn openings(trainer: State<Trainer>) -> Vec<OpeningSummary> {
    trainer.openings()
}

#[tauri::command]
fn opening(trainer: State<Trainer>, id: &str) -> Option<Opening> {
    trainer.opening(id).cloned()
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
            app.manage(Trainer::open(environment)?);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![openings, opening])
        .run(tauri::generate_context!())
        .expect("the app could not start");
}
