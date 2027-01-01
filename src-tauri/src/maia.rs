//! Fetches Maia-3, which plays like people, when the player asks for it, and asks
//! it for moves. Their computer gets the file from the makers' page. The app has
//! no copy of its own to pass on (ADR 0006).

use std::{
    fs, io,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use maia::Maia;
use reqwest::Client;
use ring::digest::{SHA256, digest};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, async_runtime::spawn_blocking, ipc::Channel};

use crate::{
    Failure, SharedTrainer,
    games::{self, GameSearch},
    logged_failure,
    packs::hex,
    stockfish::{EngineFailure, Remote, download, percent, unusable},
    with_trainer,
};

/// The file as it was in May 2026. Under this address it never changes.
const ADDRESS: &str = "https://huggingface.co/UofTCSSLab/Maia3-5M/resolve/b6559de2398d7140b985f28fd2c19fb5e47ddabe/maia3-5m.pt";

const NAME: &str = "maia3-5m.pt";
/// The file while it is fetched.
const UNFINISHED: &str = "maia3-5m.part";

/// Whether Maia-3 is fetched or removed now. One of them at a time.
#[derive(Default)]
pub struct MaiaUse(GameSearch);

/// Maia-3 in memory, from the first move it is asked for until the player leaves
/// the board.
#[derive(Default)]
pub struct KeptMaia(Mutex<Option<Maia>>);

impl KeptMaia {
    pub fn forget(&self) {
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// `None` if the file is not there, or is not the one the app knows.
    fn chances(&self, folder: &Path, position: &str, rating: u32) -> Option<Vec<(String, f64)>> {
        let mut kept = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if kept.is_none() {
            *kept = read(&folder.join(NAME));
        }
        kept.as_ref()?.chances(position, rating)
    }
}

/// What the UI needs to offer Maia-3.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MaiaStatus {
    installed: bool,
    /// How much there is to fetch.
    megabytes: u64,
    /// `None` when it may be fetched now.
    opens_in_minutes: Option<u32>,
}

#[tauri::command]
pub fn maia(app: AppHandle, trainer: SharedTrainer) -> Result<MaiaStatus, Failure> {
    Ok(MaiaStatus {
        installed: folder(&app)?.join(NAME).is_file(),
        megabytes: maia::BYTES.div_ceil(1_000_000),
        opens_in_minutes: with_trainer(&trainer, |trainer| trainer.maia_fetch_opens_in_minutes())?,
    })
}

/// Fetches Maia-3, and reports the percentage fetched. Returns what went wrong,
/// if anything did. Nothing is fetched unless the player asks for it.
#[tauri::command]
pub async fn fetch_maia(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    maia_use: State<'_, MaiaUse>,
    on_progress: Channel<u64>,
) -> Result<Option<EngineFailure>, Failure> {
    let folder = folder(&app)?;
    let client = games::client(&app)?;
    let Some(_running) = maia_use.0.start() else {
        return Ok(Some(EngineFailure::Waiting));
    };
    // It is there already, so no wait is started for it.
    if folder.join(NAME).is_file() {
        return Ok(None);
    }
    if !with_trainer(&trainer, |trainer| trainer.start_maia_fetch())? {
        return Ok(Some(EngineFailure::Waiting));
    }
    match fetch(&client, &folder, percent(on_progress)).await {
        Ok(()) => {
            with_trainer(&trainer, |trainer| trainer.maia_fetched())?;
            Ok(None)
        }
        Err(failure) => Ok(Some(failure)),
    }
}

/// Removes Maia-3 from the computer. Does nothing while it is fetched.
#[tauri::command]
pub fn remove_maia(
    app: AppHandle,
    maia_use: State<MaiaUse>,
    kept: State<KeptMaia>,
) -> Result<(), Failure> {
    let Some(_running) = maia_use.0.start() else {
        return Ok(());
    };
    kept.forget();
    remove(&folder(&app)?).map_err(logged_failure)
}

/// How likely people with `rating` are to play each move in a position in FEN.
/// `None` without Maia-3.
pub async fn chances(
    app: &AppHandle,
    position: String,
    rating: u32,
) -> Result<Option<Vec<(String, f64)>>, Failure> {
    let (app, folder) = (app.clone(), folder(app)?);
    let thinking =
        spawn_blocking(move || app.state::<KeptMaia>().chances(&folder, &position, rating));
    thinking.await.map_err(logged_failure)
}

fn folder(app: &AppHandle) -> Result<PathBuf, Failure> {
    let data = app.path().app_data_dir().map_err(logged_failure)?;
    Ok(data.join("maia"))
}

fn read(file: &Path) -> Option<Maia> {
    let content = match fs::read(file) {
        Ok(content) => content,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return None,
        Err(error) => {
            eprintln!("could not read Maia-3: {error}");
            return None;
        }
    };
    // It may have been damaged since it was fetched.
    if hex(&digest(&SHA256, &content)) != maia::SHA256 {
        eprintln!("the file with Maia-3 is not the one the app knows");
        return None;
    }
    Maia::read(&content)
}

fn remove(folder: &Path) -> io::Result<()> {
    for name in [NAME, UNFINISHED] {
        match fs::remove_file(folder.join(name)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

/// The file has another name until it is checked.
async fn fetch(
    client: &Client,
    folder: &Path,
    on_progress: impl FnMut(u64, u64),
) -> Result<(), EngineFailure> {
    fs::create_dir_all(folder).map_err(unusable)?;
    let unfinished = folder.join(UNFINISHED);
    let file = Remote {
        address: ADDRESS.to_owned(),
        bytes: maia::BYTES,
        sha256: maia::SHA256,
    };
    let fetched = download(client, &file, &unfinished, on_progress).await;
    let kept = fetched.and_then(|()| fs::rename(&unfinished, folder.join(NAME)).map_err(unusable));
    if kept.is_err() {
        let _ = fs::remove_file(&unfinished);
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::accounts::client_builder;

    const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

    #[test]
    fn a_file_the_app_does_not_know_is_not_used() {
        let folder = tempfile::tempdir().unwrap();
        let kept = KeptMaia::default();
        assert_eq!(kept.chances(folder.path(), START, 900), None);
        fs::write(folder.path().join(NAME), vec![0; maia::BYTES as usize]).unwrap();
        assert_eq!(kept.chances(folder.path(), START, 900), None);

        remove(folder.path()).unwrap();
        assert_eq!(fs::read_dir(folder.path()).unwrap().count(), 0);
        remove(folder.path()).unwrap();
    }

    #[test]
    fn the_ui_gets_the_names_it_knows() {
        let status = MaiaStatus {
            installed: false,
            megabytes: 21,
            opens_in_minutes: None,
        };
        assert_eq!(
            serde_json::to_string(&status).unwrap(),
            r#"{"installed":false,"megabytes":21,"opensInMinutes":null}"#
        );
    }

    /// Run it by hand: `cargo test -p chess-trainer -- --ignored maia_can`.
    #[test]
    #[ignore = "fetches about 21 MB from Hugging Face"]
    fn maia_can_be_fetched_and_asked() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("maia");
        let client = client_builder("test").build().unwrap();
        let mut reported = 0;
        let fetched = fetch(&client, &folder, |bytes, _| reported = bytes);
        tauri::async_runtime::block_on(fetched).unwrap();
        assert_eq!(reported, maia::BYTES);
        let chances = KeptMaia::default().chances(&folder, START, 900).unwrap();
        let most = chances
            .iter()
            .max_by(|one, other| one.1.total_cmp(&other.1));
        assert_eq!(most.unwrap().0, "e2e4");
    }
}
