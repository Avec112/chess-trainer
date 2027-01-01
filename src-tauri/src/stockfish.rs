//! Fetches Stockfish, the Engine, when the player asks for it. Their computer
//! gets the program from the Stockfish project. The app has no copy of its own
//! to pass on (ADR 0005).

use std::{
    env::consts::{ARCH, EXE_SUFFIX, OS},
    fmt::Display,
    fs::{self, File},
    io::{self, BufReader, Write},
    path::{Path, PathBuf},
};

use flate2::read::GzDecoder;
use reqwest::{Client, StatusCode};
use ring::digest::{Context, SHA256};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, async_runtime::spawn_blocking, ipc::Channel};
use zip::ZipArchive;

use crate::{
    Failure, SharedTrainer,
    engine::{self, KeptEngine},
    games::{self, GameSearch},
    logged_failure,
    packs::hex,
    with_trainer,
};

/// The version the app knows the files of. Another one needs another version
/// of the app.
const TAG: &str = "sf_19";

/// A file there never changes.
const RELEASES: &str = "https://github.com/official-stockfish/Stockfish/releases/download";

/// The file while it is fetched, and the program while it is unpacked.
const ARCHIVE: &str = "archive.part";
const UNFINISHED: &str = "program.part";

/// The file with Stockfish for one kind of computer.
#[derive(Debug, Clone, Copy)]
pub struct EngineFile {
    name: &'static str,
    bytes: u64,
    sha256: &'static str,
    /// Where the program is inside the file.
    program: &'static str,
}

/// A file to fetch, which the app knows in advance.
pub struct Remote {
    pub address: String,
    pub bytes: u64,
    pub sha256: &'static str,
}

impl EngineFile {
    fn remote(&self) -> Remote {
        Remote {
            address: format!("{RELEASES}/{TAG}/{}", self.name),
            bytes: self.bytes,
            sha256: self.sha256,
        }
    }

    /// For telling the player how much there is to fetch.
    pub fn megabytes(&self) -> u64 {
        self.bytes / 1_000_000
    }
}

/// Why the Engine was not fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum EngineFailure {
    NoConnection,
    /// The site answered with something else than a file.
    Site,
    /// The file was not the one the app knows, or it could not be stored or
    /// unpacked.
    #[serde(rename = "file")]
    Unusable,
    /// Nothing was asked for: the wait is not over, or the Engine is in use.
    Waiting,
}

/// Whether the Engine is in use: it is fetched or removed, or games are gone
/// through with it. One of them at a time, since a program that runs cannot be
/// replaced or removed on Windows.
#[derive(Default)]
pub struct EngineUse(pub GameSearch);

/// What the UI needs to offer the Engine.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    /// Whether Stockfish has a file for this computer.
    available: bool,
    installed: bool,
    /// How much there is to fetch.
    megabytes: u64,
    /// `None` when it may be fetched now.
    opens_in_minutes: Option<u32>,
    /// How many threads the computer has.
    threads: usize,
    /// How many of them a run uses now.
    cores: usize,
    /// What the player can choose between.
    steps: Vec<usize>,
}

#[tauri::command]
pub fn engine(app: AppHandle, trainer: SharedTrainer) -> Result<EngineStatus, Failure> {
    let file = file();
    let threads = engine::computer_threads();
    let cores = with_trainer(&trainer, |trainer| trainer.engine_cores())?;
    Ok(EngineStatus {
        available: file.is_some(),
        installed: installed(&folder(&app)?).is_some(),
        megabytes: file.map_or(0, |file| file.megabytes()),
        opens_in_minutes: with_trainer(&trainer, |trainer| {
            trainer.engine_fetch_opens_in_minutes()
        })?,
        threads,
        cores: engine::threads_for(cores, threads),
        steps: engine::steps(threads),
    })
}

/// How many cores the Engine may use in a run. Any number is stored: the Engine
/// gets the largest step of this computer that is not above it.
#[tauri::command]
pub fn set_engine_cores(trainer: SharedTrainer, cores: u32) -> Result<(), Failure> {
    with_trainer(&trainer, |trainer| trainer.set_engine_cores(cores))
}

/// Fetches the Engine, and reports the percentage fetched. Returns what went
/// wrong, if anything did. Nothing is fetched unless the player asks for it.
#[tauri::command]
pub async fn fetch_engine(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    engine_use: State<'_, EngineUse>,
    on_progress: Channel<u64>,
) -> Result<Option<EngineFailure>, Failure> {
    let file = file().ok_or_else(|| logged_failure("there is no engine for this computer"))?;
    let folder = folder(&app)?;
    // It gives up when GitHub is silent, not when the file takes long.
    let client = games::client(&app)?;
    let Some(_running) = engine_use.0.start() else {
        return Ok(Some(EngineFailure::Waiting));
    };
    // It is there already, so no wait is started for it.
    if installed(&folder).is_some() {
        return Ok(None);
    }
    if !with_trainer(&trainer, |trainer| trainer.start_engine_fetch())? {
        return Ok(Some(EngineFailure::Waiting));
    }
    match fetch(&client, file, &folder, percent(on_progress)).await {
        Ok(_) => {
            with_trainer(&trainer, |trainer| trainer.engine_fetched())?;
            Ok(None)
        }
        Err(failure) => Ok(Some(failure)),
    }
}

/// Reports each percentage once, from the bytes that have come and the total.
pub fn percent(on_progress: Channel<u64>) -> impl FnMut(u64, u64) {
    let mut reported = None;
    move |bytes, total| {
        let percent = bytes * 100 / total.max(1);
        if reported != Some(percent) {
            reported = Some(percent);
            // The fetch goes on even if its progress cannot be shown.
            let _ = on_progress.send(percent);
        }
    }
}

/// Removes the Engine from the computer. Does nothing while it is in use.
#[tauri::command]
pub fn remove_engine(
    app: AppHandle,
    engine_use: State<EngineUse>,
    kept: State<KeptEngine>,
) -> Result<(), Failure> {
    let Some(_running) = engine_use.0.start() else {
        return Ok(());
    };
    // Windows cannot remove a program that runs.
    kept.quit();
    remove(&folder(&app)?).map_err(logged_failure)
}

/// Where the Engine is kept.
pub fn folder(app: &AppHandle) -> Result<PathBuf, Failure> {
    let data = app.path().app_data_dir().map_err(logged_failure)?;
    Ok(data.join("engine"))
}

/// The file for this computer. `None` where Stockfish has none, so the Engine
/// is not available there. Each file finds the best program for the processor
/// by itself.
pub fn file() -> Option<EngineFile> {
    let (name, bytes, sha256, program) = match (OS, ARCH) {
        ("linux", "x86_64") => (
            "stockfish-linux-x86-64-universal.tar.gz",
            81_388_977,
            "9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f",
            "stockfish/stockfish-linux-x86-64-universal",
        ),
        ("windows", "x86_64") => (
            "stockfish-windows-x86-64-universal.zip",
            81_431_614,
            "3c8bf1f9ea66a09350a40df4f632288285ac206d99f33ab5842c408fc30b48a7",
            "stockfish/stockfish-windows-x86-64-universal.exe",
        ),
        // One program for both. Its Intel half reads the network from the other.
        ("macos", "x86_64" | "aarch64") => (
            "stockfish-macos-universal.tar.gz",
            82_323_876,
            "a1f0e3bcc5a6927a11fe6fc8e54a779754645f3c2bae2cf13420fd1957adaa77",
            "stockfish/stockfish-macos-universal",
        ),
        ("linux", "aarch64") => (
            "stockfish-linux-arm64-universal.tar.gz",
            80_181_250,
            "fe26cfd1d9db4c8af3d21e24d9ff34cacb31c1f940085a7583da11796f2bac01",
            "stockfish/stockfish-linux-arm64-universal",
        ),
        ("windows", "aarch64") => (
            "stockfish-windows-arm64-universal.zip",
            80_190_536,
            "8372ad3f0d7276deb2c70f801f541ec7db463219fc6d9c7592864e542aa4f401",
            "stockfish/stockfish-windows-arm64-universal.exe",
        ),
        _ => return None,
    };
    Some(EngineFile {
        name,
        bytes,
        sha256,
        program,
    })
}

/// Where the Engine is, if it has been fetched to `folder`.
pub fn installed(folder: &Path) -> Option<PathBuf> {
    let program = folder.join(program_name());
    program.is_file().then_some(program)
}

/// Removes the Engine from `folder`, and what a fetch that was cut off may have
/// left there.
pub fn remove(folder: &Path) -> io::Result<()> {
    for name in [&program_name(), ARCHIVE, UNFINISHED] {
        match fs::remove_file(folder.join(name)) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
            _ => {}
        }
    }
    Ok(())
}

/// Fetches the file, checks it and unpacks the program to `folder`. Returns
/// where the program is. Reports how many bytes have come, and out of how many.
/// Only one fetch to a folder at a time.
pub async fn fetch(
    client: &Client,
    file: EngineFile,
    folder: &Path,
    on_progress: impl FnMut(u64, u64),
) -> Result<PathBuf, EngineFailure> {
    fs::create_dir_all(folder).map_err(unusable)?;
    let archive = folder.join(ARCHIVE);
    let program = async {
        download(client, &file.remote(), &archive, on_progress).await?;
        let (archive, folder) = (archive.clone(), folder.to_owned());
        // Takes a second or two, which nothing else here should wait for.
        spawn_blocking(move || unpack(&archive, &file, &folder))
            .await
            .map_err(unusable)?
    }
    .await;
    // However it went, the program is all that is kept.
    let _ = fs::remove_file(&archive);
    program
}

/// Fetches the file to `archive`, and checks it. What is there is of no use if
/// this fails.
pub async fn download(
    client: &Client,
    file: &Remote,
    archive: &Path,
    mut on_progress: impl FnMut(u64, u64),
) -> Result<(), EngineFailure> {
    let mut response = client
        .get(&file.address)
        .send()
        .await
        .map_err(no_connection)?;
    if response.status() != StatusCode::OK {
        eprintln!(
            "could not fetch {}: the site answered {}",
            file.address,
            response.status()
        );
        return Err(EngineFailure::Site);
    }
    let mut arriving = Arriving::to(archive, file).map_err(unusable)?;
    while let Some(chunk) = response.chunk().await.map_err(no_connection)? {
        on_progress(arriving.add(&chunk)?, file.bytes);
    }
    arriving.finish()
}

/// The file while it arrives: stored and checked piece by piece.
struct Arriving<'a> {
    file: &'a Remote,
    archive: File,
    checksum: Context,
    bytes: u64,
}

impl<'a> Arriving<'a> {
    fn to(archive: &Path, file: &'a Remote) -> io::Result<Self> {
        Ok(Self {
            file,
            archive: File::create(archive)?,
            checksum: Context::new(&SHA256),
            bytes: 0,
        })
    }

    /// Returns how many bytes have come. More than the file has are refused.
    fn add(&mut self, chunk: &[u8]) -> Result<u64, EngineFailure> {
        self.bytes += chunk.len() as u64;
        if self.bytes > self.file.bytes {
            return Err(unusable("the file is larger than the one the app knows"));
        }
        self.checksum.update(chunk);
        self.archive.write_all(chunk).map_err(unusable)?;
        Ok(self.bytes)
    }

    /// A file with another checksum is thrown away without being unpacked.
    fn finish(self) -> Result<(), EngineFailure> {
        if hex(&self.checksum.finish()) != self.file.sha256 {
            return Err(unusable("the checksum does not match"));
        }
        Ok(())
    }
}

/// The name has the version, so that another one is never taken for this one.
fn program_name() -> String {
    format!("stockfish-{TAG}{EXE_SUFFIX}")
}

/// Unpacks the program and nothing else. It has another name until all of it is
/// there, so that half a program can never be started.
fn unpack(archive: &Path, file: &EngineFile, folder: &Path) -> Result<PathBuf, EngineFailure> {
    let (unfinished, program) = (folder.join(UNFINISHED), folder.join(program_name()));
    let unpacked =
        write_program(archive, file, &unfinished).and_then(|()| fs::rename(&unfinished, &program));
    if let Err(error) = unpacked {
        let _ = fs::remove_file(&unfinished);
        return Err(unusable(format!("{}: {error}", file.program)));
    }
    Ok(program)
}

fn write_program(archive: &Path, file: &EngineFile, to: &Path) -> io::Result<()> {
    let archive = File::open(archive)?;
    let mut to = File::create(to)?;
    if file.name.ends_with(".zip") {
        let mut archive = ZipArchive::new(archive)?;
        io::copy(&mut archive.by_name(file.program)?, &mut to)?;
    } else {
        let mut archive = tar::Archive::new(GzDecoder::new(BufReader::new(archive)));
        let mut entries = archive.entries()?;
        let mut program = loop {
            let entry = entries.next().ok_or(io::ErrorKind::NotFound)??;
            if entry.path()?.as_ref() == Path::new(file.program) {
                break entry;
            }
        };
        io::copy(&mut program, &mut to)?;
    }
    #[cfg(unix)]
    to.set_permissions(std::os::unix::fs::PermissionsExt::from_mode(0o755))?;
    // On the disk before it gets its name.
    to.sync_all()
}

fn no_connection(error: reqwest::Error) -> EngineFailure {
    eprintln!("could not fetch a file: {error}");
    EngineFailure::NoConnection
}

pub fn unusable(reason: impl Display) -> EngineFailure {
    eprintln!("the file could not be used: {reason}");
    EngineFailure::Unusable
}

#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use flate2::{Compression, write::GzEncoder};
    use zip::{ZipWriter, write::SimpleFileOptions};

    use super::*;
    use crate::{accounts::client_builder, engine::Engine};

    const PROGRAM: &str = "stockfish/stockfish-test";

    /// As Stockfish packs it: the program among other files.
    const FILES: [(&str, &[u8]); 3] = [
        ("stockfish/README.md", b"read me"),
        (PROGRAM, b"the program"),
        ("stockfish/src/main.cpp", b"the source"),
    ];

    fn tar_gz(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut archive = tar::Builder::new(GzEncoder::new(vec![], Compression::fast()));
        for (path, content) in files {
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            archive.append_data(&mut header, path, *content).unwrap();
        }
        archive.into_inner().unwrap().finish().unwrap()
    }

    fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let mut archive = ZipWriter::new(Cursor::new(vec![]));
        for (path, content) in files {
            archive
                .start_file(*path, SimpleFileOptions::default())
                .unwrap();
            archive.write_all(content).unwrap();
        }
        archive.finish().unwrap().into_inner()
    }

    fn checksum(content: &[u8]) -> String {
        hex(&ring::digest::digest(&SHA256, content))
    }

    fn file(name: &'static str, content: &[u8]) -> EngineFile {
        EngineFile {
            name,
            bytes: content.len() as u64,
            sha256: checksum(content).leak(),
            program: PROGRAM,
        }
    }

    fn names(folder: &Path) -> Vec<String> {
        let names = fs::read_dir(folder).unwrap();
        let mut names: Vec<_> = names
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn only_the_program_is_unpacked() {
        for (name, content) in [("a.tar.gz", tar_gz(&FILES)), ("a.zip", zip(&FILES))] {
            let folder = tempfile::tempdir().unwrap();
            let archive = folder.path().join(ARCHIVE);
            fs::write(&archive, &content).unwrap();
            assert_eq!(installed(folder.path()), None, "{name}");

            let program = unpack(&archive, &file(name, &content), folder.path()).unwrap();
            assert_eq!(fs::read(&program).unwrap(), b"the program", "{name}");
            assert_eq!(installed(folder.path()), Some(program.clone()), "{name}");
            assert_eq!(names(folder.path()), [ARCHIVE, &program_name()], "{name}");
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let mode = fs::metadata(&program).unwrap().permissions().mode();
                assert_eq!(mode & 0o777, 0o755, "{name}");
            }

            remove(folder.path()).unwrap();
            assert!(names(folder.path()).is_empty(), "{name}");
            remove(folder.path()).unwrap();
        }
    }

    #[test]
    fn the_ui_gets_the_names_it_knows() {
        let names = [
            EngineFailure::NoConnection,
            EngineFailure::Site,
            EngineFailure::Unusable,
            EngineFailure::Waiting,
        ]
        .map(|failure| serde_json::to_value(failure).unwrap());
        assert_eq!(names, ["no-connection", "site", "file", "waiting"]);
        let status = EngineStatus {
            available: true,
            installed: false,
            megabytes: 81,
            opens_in_minutes: Some(10),
            threads: 24,
            cores: 4,
            steps: vec![1, 2, 4, 8],
        };
        assert_eq!(
            serde_json::to_string(&status).unwrap(),
            r#"{"available":true,"installed":false,"megabytes":81,"opensInMinutes":10,"threads":24,"cores":4,"steps":[1,2,4,8]}"#
        );
    }

    #[test]
    fn a_file_without_the_program_is_not_used() {
        let others = [FILES[0], FILES[2]];
        for (name, content) in [
            ("a.tar.gz", tar_gz(&others)),
            ("a.zip", zip(&others)),
            ("a.tar.gz", b"something else".to_vec()),
            ("a.zip", b"something else".to_vec()),
        ] {
            let folder = tempfile::tempdir().unwrap();
            let archive = folder.path().join(ARCHIVE);
            fs::write(&archive, &content).unwrap();
            let unpacked = unpack(&archive, &file(name, &content), folder.path());
            assert_eq!(unpacked, Err(EngineFailure::Unusable), "{name}");
            assert_eq!(names(folder.path()), [ARCHIVE], "{name}");
        }
    }

    #[test]
    fn a_file_is_only_kept_if_it_is_the_one_the_app_knows() {
        let content = tar_gz(&FILES);
        let file = file("a.tar.gz", &content).remote();
        let folder = tempfile::tempdir().unwrap();
        let arrive = |pieces: &[&[u8]]| {
            let mut arriving = Arriving::to(&folder.path().join(ARCHIVE), &file).unwrap();
            let mut bytes = 0;
            for piece in pieces {
                bytes = arriving.add(piece)?;
            }
            arriving.finish().map(|()| bytes)
        };
        let (start, end) = content.split_at(10);
        assert_eq!(arrive(&[start, end]), Ok(file.bytes));
        assert_eq!(fs::read(folder.path().join(ARCHIVE)).unwrap(), content);

        let mut changed = content.clone();
        changed[12] ^= 1;
        for other in [&[&changed[..]][..], &[start], &[start, end, b"more"]] {
            assert_eq!(arrive(other), Err(EngineFailure::Unusable));
        }
    }

    /// Run it by hand: `cargo test -p chess-trainer -- --ignored the_engine_can`.
    #[test]
    #[ignore = "fetches about 80 MB from GitHub"]
    fn the_engine_can_be_fetched() {
        let folder = tempfile::tempdir().unwrap();
        let folder = folder.path().join("engine");
        let file = super::file().unwrap();
        let client = client_builder("test").build().unwrap();
        let mut reported = 0;
        let on_progress = |bytes, total| {
            assert!(reported <= bytes && bytes <= total);
            reported = bytes;
        };
        let fetched = fetch(&client, file, &folder, on_progress);
        let program = tauri::async_runtime::block_on(fetched).unwrap();
        assert_eq!(reported, file.bytes);
        assert_eq!(names(&folder), [program_name()]);
        Engine::start(&program, 1).unwrap();
    }
}
