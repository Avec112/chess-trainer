//! Finds newer versions of the app on GitHub Releases and installs them when
//! the player agrees.

use std::{sync::Mutex, time::Duration};

use jiff::Zoned;
use tauri::{AppHandle, State, async_runtime::spawn_blocking, ipc::Channel};
use tauri_plugin_opener::OpenerExt;
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::{Failure, SharedTrainer, check_times::CheckTimes, with_trainer};

const DOWNLOAD_PAGE: &str = "https://github.com/Avec112/chess-trainer/releases/latest";

/// How long GitHub may be silent, both when checking and in the middle of a download.
const SILENCE_LIMIT: Duration = Duration::from_secs(30);

#[derive(Default)]
pub struct Updates {
    times: Mutex<CheckTimes>,
    /// The newer version found last. Nothing of it is downloaded yet.
    found: Mutex<Option<Update>>,
}

/// Looks for a newer version if it is time to, and returns its number. The UI
/// asks every minute. A check that fails is only logged, since the app works
/// just as well offline.
#[tauri::command]
pub async fn check_for_update(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    updates: State<'_, Updates>,
) -> Result<Option<String>, Failure> {
    // Without the player's settings, assume they do not want the check.
    let allowed = with_trainer(&trainer, |trainer| trainer.update_checks_on()).unwrap_or(false);
    if !allowed || !is_due(&updates)? {
        return Ok(None);
    }
    match find_update(&app).await {
        Ok(update) => {
            let version = update.as_ref().map(|update| update.version.clone());
            *updates.found.lock().map_err(|_| Failure::Other)? = update;
            Ok(version)
        }
        Err(error) => {
            eprintln!("could not look for a newer version: {error}");
            updates.times.lock().map_err(|_| Failure::Other)?.failed();
            Ok(None)
        }
    }
}

fn is_due(updates: &Updates) -> Result<bool, Failure> {
    let mut times = updates.times.lock().map_err(|_| Failure::Other)?;
    times.start_if_due(&Zoned::now()).map_err(log)
}

async fn find_update(app: &AppHandle) -> tauri_plugin_updater::Result<Option<Update>> {
    app.updater_builder()
        .configure_client(|client| {
            client
                .connect_timeout(SILENCE_LIMIT)
                .read_timeout(SILENCE_LIMIT)
        })
        .build()?
        .check()
        .await
}

/// Downloads and installs the version found last, then restarts the app in it.
/// Reports the percentage downloaded. Only returns if something went wrong.
#[tauri::command]
pub async fn install_update(
    app: AppHandle,
    updates: State<'_, Updates>,
    on_progress: Channel<u64>,
) -> Result<(), Failure> {
    let found = updates.found.lock().map_err(|_| Failure::Other)?.clone();
    let update = found.ok_or(Failure::Other)?;

    let mut downloaded = 0;
    let mut reported = None;
    let package = update
        .download(
            |chunk, total| {
                downloaded += chunk as u64;
                let percent = total.map(|total| downloaded * 100 / total.max(1));
                if percent != reported {
                    reported = percent;
                    // The download goes on even if its progress cannot be shown.
                    percent.map(|percent| on_progress.send(percent));
                }
            },
            || {},
        )
        .await
        .map_err(log)?;

    // Waits for the player's password when the package manager needs it.
    // On Windows, the installer ends the app here and starts the new version.
    spawn_blocking(move || update.install(package))
        .await
        .map_err(log)?
        .map_err(log)?;
    app.restart()
}

/// Opens the page with all packages in the player's browser.
#[tauri::command]
pub fn open_download_page(app: AppHandle) -> Result<(), Failure> {
    app.opener()
        .open_url(DOWNLOAD_PAGE, None::<&str>)
        .map_err(log)
}

fn log(error: impl std::fmt::Display) -> Failure {
    eprintln!("{error}");
    Failure::Other
}
