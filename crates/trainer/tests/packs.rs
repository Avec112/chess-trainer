//! Packs of Exercises that the player fetches.

mod common;

use std::{collections::HashMap, path::Path};

use common::{Calendar, trainer};
use trainer::{Content, ExerciseFile, Level, Motif, MotifSummary, Pack, Trainer};

const MATE: Motif = Motif::MateInOne;
const PACKS: &str = "mate-in-one,beginner,1,2,40,aa
mate-in-one,beginner,2,1,20,bb
mate-in-one,improving,1,1,20,cc
mate-in-two,beginner,1,1,20,dd
";

/// `count` Exercises with ids that start with `name`.
fn rows(name: &str, count: usize) -> String {
    (0..count)
        .map(|id| format!("{name}{id},7k/p5pp/8/8/8/8/4Q1PP/3R2K1 b - - 0 1,a7a6 d1d8\n"))
        .collect()
}

fn open(calendar: &Calendar, database: &Path, in_app: usize) -> Trainer {
    let rows = rows("app", in_app);
    let content = Content {
        exercises: &[ExerciseFile {
            motif: MATE,
            level: Level::Beginner,
            rows: &rows,
        }],
        packs: Some(PACKS),
        ..Content::default()
    };
    Trainer::with_content(calendar.environment(database), content).unwrap()
}

fn summary(trainer: &Trainer) -> MotifSummary {
    trainer.exercises_screen().unwrap().motifs.remove(0)
}

fn wait(trainer: &Trainer) -> Option<u32> {
    trainer.exercises_screen().unwrap().fetch_opens_in_minutes
}

fn fetch(trainer: &mut Trainer) -> Pack {
    let pack = trainer.start_fetch(MATE).unwrap().unwrap();
    let rows = rows(&pack.name(), pack.exercises);
    trainer.save_pack(&pack, &rows).unwrap();
    pack
}

#[test]
fn a_pack_is_kept_and_never_fetched_again() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, &database, 1);
    let before = summary(&trainer);
    assert_eq!((before.total, before.fetched), (1, 0));
    let next = before.next_pack.unwrap();
    assert_eq!((next.exercises, next.bytes), (2, 40));

    assert_eq!(fetch(&mut trainer).name(), "mate-in-one-beginner-1");
    let after = summary(&trainer);
    assert_eq!((after.total, after.fetched), (3, 2));
    assert_eq!(after.next_pack.as_ref().unwrap().exercises, 1);
    // They are asked like any others.
    let session = trainer.start_exercises(Some(MATE)).unwrap().unwrap();
    assert_eq!(session.progress.total, 3);

    trainer.reset_progress().unwrap();
    drop(trainer);
    calendar.advance_minutes(10);
    let mut trainer = open(&calendar, &database, 1);
    assert_eq!(summary(&trainer), after);
    assert_eq!(fetch(&mut trainer).name(), "mate-in-one-beginner-2");
    calendar.advance_minutes(10);
    assert_eq!(summary(&trainer).next_pack, None);
    assert_eq!(trainer.start_fetch(MATE).unwrap(), None);
    assert_eq!(wait(&trainer), None, "nothing was fetched");
}

#[test]
fn packs_follow_the_level() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"), 1);
    fetch(&mut trainer);
    trainer.set_level(Level::Improving).unwrap();
    assert_eq!(summary(&trainer).fetched, 0);
    calendar.advance_minutes(10);
    assert_eq!(fetch(&mut trainer).name(), "mate-in-one-improving-1");
}

#[test]
fn the_player_waits_after_a_fetch_also_after_a_restart() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, &database, 1);
    assert_eq!(wait(&trainer), None);
    fetch(&mut trainer);
    assert_eq!(wait(&trainer), Some(10));
    calendar.advance_minutes(9);
    let mut trainer = open(&calendar, &database, 1);
    assert_eq!(wait(&trainer), Some(1));
    // The wait is for all Motifs.
    assert_eq!(trainer.start_fetch(MATE).unwrap(), None);
    assert_eq!(trainer.start_fetch(Motif::MateInTwo).unwrap(), None);
    calendar.advance_minutes(1);
    assert_eq!(wait(&trainer), None);
    assert!(trainer.start_fetch(Motif::MateInTwo).unwrap().is_some());
}

#[test]
fn the_wait_doubles_with_each_failure_up_to_a_day() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"), 1);
    for minutes in [10, 20, 40, 80, 160, 320, 640, 1280, 1440, 1440] {
        // It has failed until it is saved, also if the app is closed.
        assert!(trainer.start_fetch(MATE).unwrap().is_some());
        assert_eq!(wait(&trainer), Some(minutes));
        calendar.advance_minutes(i64::from(minutes) - 1);
        assert_eq!(trainer.start_fetch(MATE).unwrap(), None);
        calendar.advance_minutes(1);
    }
    fetch(&mut trainer);
    assert_eq!(wait(&trainer), Some(10));
    calendar.advance_minutes(10);
    trainer.start_fetch(MATE).unwrap();
    assert_eq!(wait(&trainer), Some(10));
}

#[test]
fn a_clock_that_was_ahead_does_not_lock_the_button() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"), 1);
    calendar.advance(365);
    fetch(&mut trainer);
    calendar.advance(-365);
    assert_eq!(wait(&trainer), None);
}

#[test]
fn more_are_recommended_when_fewer_than_200_are_unsolved() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"), 200);
    let recommended = |trainer: &Trainer| summary(trainer).next_pack.unwrap().is_recommended;
    assert!(!recommended(&trainer));
    trainer.start_exercises(Some(MATE)).unwrap();
    trainer.play_exercise_move("d1", "d8", 0).unwrap();
    assert!(recommended(&trainer));
}

#[test]
fn a_pack_with_invalid_exercises_is_not_saved() {
    let calendar = Calendar::starting_in_january();
    let mut trainer = open(&calendar, Path::new(":memory:"), 1);
    let pack = trainer.start_fetch(MATE).unwrap().unwrap();
    assert!(trainer.save_pack(&pack, "not an exercise").is_err());
    assert_eq!(summary(&trainer).fetched, 0);
}

#[test]
fn the_shipped_list_has_packs_for_every_level() {
    let list = include_str!("../../../content/exercises/packs.csv");
    let mut trainer = trainer();
    for level in Level::ALL {
        trainer.set_level(level).unwrap();
        for it in trainer.exercises_screen().unwrap().motifs {
            // Those for tactics are not published yet.
            if !list.contains(it.motif.name()) {
                assert_eq!(it.next_pack, None);
                continue;
            }
            let next = it.next_pack.unwrap();
            assert!((300..=1000).contains(&next.exercises));
            assert!(next.is_recommended);
        }
    }
    let mut last = HashMap::new();
    for row in list.lines() {
        let fields: Vec<_> = row.split(',').collect();
        let last: &mut usize = last.entry((fields[0], fields[1])).or_default();
        *last += 1;
        assert_eq!(fields[2], last.to_string(), "in order, from 1");
        assert_eq!(fields[5].len(), 64);
    }
}

#[test]
fn a_row_may_name_the_release_of_the_pack() {
    let open = |end: &str| {
        let row = format!("mate-in-one,beginner,1,2,40,aa{end}");
        let content = Content {
            packs: Some(&row),
            ..Content::default()
        };
        let calendar = Calendar::starting_in_january();
        Trainer::with_content(calendar.environment(Path::new(":memory:")), content)
    };
    for (end, release) in [
        ("", "exercises-1"),
        (",exercises-1", "exercises-1"),
        (",exercises-12", "exercises-12"),
    ] {
        let pack = open(end).unwrap().start_fetch(MATE).unwrap().unwrap();
        assert_eq!(pack.release, release);
    }
    // It becomes a part of an address.
    for end in [
        ",",
        ",exercises-",
        ",exercises-2/../x",
        ",exercises-+2",
        ",Exercises-2",
        ",v0.4.0",
        ",exercises-2,more",
    ] {
        assert!(open(end).is_err(), "{end}");
    }
}

/// Run it by hand when the list changes, with the unpacked files:
/// `PACKS=<folder> cargo test --release -p trainer --test packs -- --ignored`.
#[test]
#[ignore = "needs the packs, which are not in the repository"]
fn every_listed_pack_can_be_saved() {
    let folder = std::env::var("PACKS").unwrap();
    let list = include_str!("../../../content/exercises/packs.csv");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(Path::new(":memory:"));
    let mut saved = 0;
    for level in Level::ALL {
        trainer.set_level(level).unwrap();
        for motif in Motif::ALL {
            while let Some(pack) = trainer.start_fetch(motif).unwrap() {
                let file = Path::new(&folder).join(format!("{}.csv", pack.name()));
                let rows = std::fs::read_to_string(file).unwrap();
                assert_eq!(rows.lines().count(), pack.exercises);
                trainer.save_pack(&pack, &rows).unwrap();
                calendar.advance_minutes(10);
                saved += 1;
            }
        }
    }
    assert_eq!(saved, list.lines().count());
}
