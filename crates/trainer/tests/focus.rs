//! What the player focuses on, and what is turned down.

mod common;

use std::path::PathBuf;

use common::{Calendar, back_to_0_6_0, learn, trainer};
use trainer::{
    FocusChoices, FocusItem, MOST_CHOSEN, Motif, Side, TrainedIn, Trainer, TrainerError,
};

fn opening(id: &str) -> FocusItem {
    FocusItem::Opening { id: id.into() }
}

fn motif(motif: Motif) -> FocusItem {
    FocusItem::Motif { motif }
}

fn italian() -> TrainedIn {
    TrainedIn::Opening {
        id: "italian-game".into(),
        name: "Italian Game".into(),
        side: Side::White,
    }
}

fn row(motif: Motif) -> TrainedIn {
    TrainedIn::Motif { motif }
}

fn choose(trainer: &mut Trainer, item: &FocusItem) -> bool {
    trainer.choose_focus(item).unwrap()
}

fn chosen(trainer: &Trainer) -> Vec<TrainedIn> {
    trainer.focus().unwrap().chosen
}

fn three(trainer: &mut Trainer) {
    for item in [Motif::Fork, Motif::Pin, Motif::Skewer] {
        assert!(choose(trainer, &motif(item)));
    }
}

const THREE: [Motif; 3] = [Motif::Fork, Motif::Pin, Motif::Skewer];

struct Saved {
    _folder: tempfile::TempDir,
    database: PathBuf,
    calendar: Calendar,
}

impl Saved {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self {
            database: folder.path().join("progress.sqlite"),
            calendar: Calendar::starting_in_january(),
            _folder: folder,
        }
    }

    fn open(&self) -> Trainer {
        self.calendar.open(&self.database)
    }

    fn connection(&self) -> rusqlite::Connection {
        rusqlite::Connection::open(&self.database).unwrap()
    }
}

#[test]
fn what_is_chosen_is_remembered_in_order() {
    let saved = Saved::new();
    let mut trainer = saved.open();
    assert!(choose(&mut trainer, &motif(Motif::YourGames)));
    assert!(choose(&mut trainer, &opening("italian-game")));
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    drop(trainer);

    let expected = [row(Motif::YourGames), italian(), row(Motif::Fork)];
    assert_eq!(chosen(&saved.open()), expected);
}

#[test]
fn a_fourth_is_refused() {
    let mut trainer = trainer();
    three(&mut trainer);
    assert_eq!(MOST_CHOSEN, 3);
    assert!(!choose(&mut trainer, &opening("italian-game")));
    assert_eq!(chosen(&trainer), THREE.map(row));

    trainer.forget_focus(&motif(Motif::Pin)).unwrap();
    assert!(choose(&mut trainer, &opening("italian-game")));
}

#[test]
fn choosing_again_keeps_the_place() {
    let mut trainer = trainer();
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    assert!(choose(&mut trainer, &motif(Motif::Pin)));
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    assert!(choose(&mut trainer, &motif(Motif::Skewer)));
    assert!(choose(&mut trainer, &motif(Motif::Pin)));
    assert_eq!(chosen(&trainer), THREE.map(row));
}

#[test]
fn turning_down_takes_it_out_of_focus() {
    let mut trainer = trainer();
    three(&mut trainer);
    trainer.turn_down(&motif(Motif::Fork)).unwrap();
    let expected = FocusChoices {
        chosen: vec![row(Motif::Pin), row(Motif::Skewer)],
        turned_down: vec![row(Motif::Fork)],
    };
    assert_eq!(trainer.focus().unwrap(), expected);

    trainer.forget_focus(&motif(Motif::Fork)).unwrap();
    assert_eq!(trainer.focus().unwrap().turned_down, []);
}

#[test]
fn choosing_what_is_turned_down_makes_it_chosen() {
    let mut trainer = trainer();
    trainer.turn_down(&motif(Motif::Fork)).unwrap();
    assert!(choose(&mut trainer, &motif(Motif::Pin)));
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    let expected = FocusChoices {
        chosen: vec![row(Motif::Pin), row(Motif::Fork)],
        turned_down: vec![],
    };
    assert_eq!(trainer.focus().unwrap(), expected);
}

#[test]
fn an_opening_the_app_does_not_have_takes_no_place() {
    let saved = Saved::new();
    let mut trainer = saved.open();
    saved
        .connection()
        .execute(
            "INSERT INTO focus (kind, name, is_turned_down) VALUES ('opening', 'gone', 0)",
            (),
        )
        .unwrap();
    assert_eq!(chosen(&trainer), []);
    three(&mut trainer);
    assert_eq!(chosen(&trainer), THREE.map(row));
}

#[test]
fn an_unknown_opening_cannot_be_chosen() {
    let mut trainer = trainer();
    let unknown = opening("gone");
    let is_unknown = |error| matches!(error, TrainerError::UnknownOpening(id) if id == "gone");
    assert!(is_unknown(trainer.choose_focus(&unknown).unwrap_err()));
    assert!(is_unknown(trainer.turn_down(&unknown).unwrap_err()));
    assert!(is_unknown(trainer.forget_focus(&unknown).unwrap_err()));
}

#[test]
fn reset_progress_keeps_the_focus() {
    let mut trainer = trainer();
    three(&mut trainer);
    trainer.turn_down(&opening("italian-game")).unwrap();
    let before = trainer.focus().unwrap();
    trainer.reset_progress().unwrap();
    assert_eq!(trainer.focus().unwrap(), before);
}

#[test]
fn what_is_chosen_comes_first_among_what_is_trained() {
    let saved = Saved::new();
    let mut trainer = saved.open();
    learn(&mut trainer, "italian-giuoco-pianissimo");
    saved
        .connection()
        .execute("UPDATE line_try SET millis = 60000", ())
        .unwrap();
    learn(&mut trainer, "london-c5");
    saved
        .connection()
        .execute(
            "UPDATE line_try SET millis = 1000 WHERE line_id = 'london-c5'",
            (),
        )
        .unwrap();
    let rows = |trainer: &Trainer| {
        let trained = trainer.dashboard().unwrap().trained.into_iter();
        trained.map(|it| it.what).collect::<Vec<_>>()
    };
    let before = rows(&trainer);
    assert_eq!(before[0], italian());

    // A chosen Motif that is not trained gets no row.
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    assert!(choose(&mut trainer, &opening("london-system")));
    assert_eq!(rows(&trainer), [before[1].clone(), italian()]);
}

#[test]
fn a_database_from_0_6_0_gets_an_empty_focus() {
    let saved = Saved::new();
    drop(saved.open());
    back_to_0_6_0(&saved.connection());

    let mut trainer = saved.open();
    let empty = FocusChoices {
        chosen: vec![],
        turned_down: vec![],
    };
    assert_eq!(trainer.focus().unwrap(), empty);
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
}
