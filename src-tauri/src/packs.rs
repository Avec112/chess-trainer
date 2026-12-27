//! Fetches Packs of Exercises from GitHub when the player asks for one. The
//! Trainer decides which, and how long to wait between them.

use std::{fmt::Display, io::Read, time::Duration};

use flate2::read::GzDecoder;
use reqwest::{Client, StatusCode};
use ring::digest::{SHA256, digest};
use serde::Serialize;
use tauri::AppHandle;
use trainer::{Motif, Pack};

use crate::{Failure, SharedTrainer, accounts::client_builder, logged_failure, with_trainer};

/// The Packs are in releases of their own. A file there never changes.
const RELEASES: &str = "https://github.com/Avec112/chess-trainer/releases/download";

/// Less than the wait after a fetch, so there is never more than one at a time.
const TIME_LIMIT: Duration = Duration::from_secs(60);

/// Why a Pack was not fetched.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum PackFailure {
    NoConnection,
    /// The answer was not the file in the list.
    Site,
}

/// Fetches and stores the next Pack with a Motif. Does nothing while the player
/// has to wait. Returns what went wrong, if anything did.
#[tauri::command]
pub async fn fetch_pack(
    app: AppHandle,
    trainer: SharedTrainer<'_>,
    motif: Motif,
) -> Result<Option<PackFailure>, Failure> {
    let client = client_builder(&app.package_info().version.to_string())
        .timeout(TIME_LIMIT)
        .build()
        .map_err(logged_failure)?;
    let Some(pack) = with_trainer(&trainer, |trainer| trainer.start_fetch(motif))? else {
        return Ok(None);
    };
    match fetch(&client, &pack).await {
        Ok(rows) => {
            with_trainer(&trainer, |trainer| trainer.save_pack(&pack, &rows))?;
            Ok(None)
        }
        Err(failure) => Ok(Some(failure)),
    }
}

async fn fetch(client: &Client, pack: &Pack) -> Result<String, PackFailure> {
    let mut response = client
        .get(address(pack))
        .send()
        .await
        .map_err(no_connection)?;
    if response.status() != StatusCode::OK {
        return Err(unusable(format!("GitHub answered {}", response.status())));
    }
    let mut file = vec![];
    while let Some(chunk) = response.chunk().await.map_err(no_connection)? {
        file.extend_from_slice(&chunk);
        if file.len() > pack.bytes {
            break;
        }
    }
    unpack(&file, &pack.sha256)
}

fn address(pack: &Pack) -> String {
    format!("{RELEASES}/{}/{}.csv.gz", pack.release, pack.name())
}

/// A file with another checksum is thrown away without being unpacked.
fn unpack(file: &[u8], sha256: &str) -> Result<String, PackFailure> {
    let found = digest(&SHA256, file);
    let found: String = found
        .as_ref()
        .iter()
        .map(|it| format!("{it:02x}"))
        .collect();
    if found != sha256 {
        return Err(unusable("the checksum does not match"));
    }
    let mut rows = String::new();
    GzDecoder::new(file)
        .read_to_string(&mut rows)
        .map_err(unusable)?;
    Ok(rows)
}

fn no_connection(error: reqwest::Error) -> PackFailure {
    eprintln!("could not fetch a pack: {error}");
    PackFailure::NoConnection
}

fn unusable(reason: impl Display) -> PackFailure {
    eprintln!("a pack could not be used: {reason}");
    PackFailure::Site
}

#[cfg(test)]
mod tests {
    use std::io::Write;

    use flate2::{Compression, write::GzEncoder};
    use trainer::{Content, Environment, Trainer};

    use super::*;

    #[test]
    fn a_file_is_only_used_if_its_checksum_matches() {
        let mut encoder = GzEncoder::new(vec![], Compression::best());
        encoder.write_all(b"a,b,c\n").unwrap();
        let mut file = encoder.finish().unwrap();
        let sum = digest(&SHA256, &file);
        let sum: String = sum.as_ref().iter().map(|it| format!("{it:02x}")).collect();
        assert_eq!(unpack(&file, &sum).unwrap(), "a,b,c\n");
        assert_eq!(unpack(&file[1..], &sum), Err(PackFailure::Site));
        file[12] ^= 1;
        assert_eq!(unpack(&file, &sum), Err(PackFailure::Site));
    }

    #[test]
    fn the_address_has_the_release_of_the_pack() {
        for (row, expected) in [
            (
                "mate-in-one,beginner,1,2,40,aa",
                "exercises-1/mate-in-one-beginner-1.csv.gz",
            ),
            (
                "fork,beginner,3,2,40,aa,exercises-2",
                "exercises-2/fork-beginner-3.csv.gz",
            ),
        ] {
            let environment = Environment {
                clock: Box::new(jiff::Zoned::now),
                seed: 1,
                database: ":memory:".into(),
            };
            let content = Content {
                packs: Some(row),
                ..Content::default()
            };
            let mut trainer = Trainer::with_content(environment, content).unwrap();
            let motif = if row.starts_with("fork") {
                Motif::Fork
            } else {
                Motif::MateInOne
            };
            let pack = trainer.start_fetch(motif).unwrap().unwrap();
            let releases = "https://github.com/Avec112/chess-trainer/releases/download";
            assert_eq!(address(&pack), format!("{releases}/{expected}"));
        }
    }

    /// Run it by hand: `cargo test -p chess-trainer -- --ignored a_pack`.
    #[test]
    #[ignore = "asks GitHub on the network"]
    fn a_pack_can_be_fetched() {
        // One from each release.
        for motif in [Motif::DefendAgainstMate, Motif::Fork] {
            let mut trainer = Trainer::open(Environment {
                clock: Box::new(jiff::Zoned::now),
                seed: 1,
                database: ":memory:".into(),
            })
            .unwrap();
            let pack = trainer.start_fetch(motif).unwrap();
            let pack = pack.unwrap();
            let client = client_builder("test").timeout(TIME_LIMIT).build().unwrap();
            let rows = tauri::async_runtime::block_on(fetch(&client, &pack)).unwrap();
            assert_eq!(rows.lines().count(), pack.exercises);
            trainer.save_pack(&pack, &rows).unwrap();
        }
    }
}
