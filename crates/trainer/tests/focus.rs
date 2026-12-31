//! What the player focuses on, and what is turned down.

mod common;

use std::path::PathBuf;

use common::{
    Calendar, back_to_0_6_0, environment, learn, trainer, trainer_with_shared_place,
    trainer_with_unsuggested_opening,
};
use trainer::{
    Amount, Content, ExerciseFile, FocusChoices, FocusItem, InFocus, Level, MOST_CHOSEN, Motif,
    Side, TrainNext, TrainedIn, Trainer, TrainerError,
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

fn in_focus(trainer: &Trainer) -> Vec<InFocus> {
    trainer.dashboard().unwrap().focus.chosen
}

/// Done, of, and what comes next for the only one chosen.
fn progress(trainer: &Trainer) -> (usize, usize, TrainNext) {
    let [it] = <[InFocus; 1]>::try_from(in_focus(trainer)).unwrap();
    (it.done, it.of, it.next)
}

fn learn_next(line: &str) -> TrainNext {
    TrainNext::Learn {
        line_id: line.into(),
    }
}

fn suggestion(trainer: &Trainer) -> Option<String> {
    let line = trainer.start_screen().unwrap().line_to_learn;
    line.map(|line| line.line)
}

const SCANDINAVIAN: [&str; 5] = [
    "scandinavian-main-line",
    "scandinavian-e5",
    "scandinavian-nc3-nd5-nf3",
    "scandinavian-nf3-ne5-castles",
    "scandinavian-bd2-bc4",
];

#[test]
fn an_opening_in_focus_shows_its_lines() {
    let mut trainer = trainer();
    assert!(choose(&mut trainer, &opening("scandinavian-defense")));
    assert_eq!(progress(&trainer), (0, 5, learn_next(SCANDINAVIAN[0])));

    learn(&mut trainer, SCANDINAVIAN[0]);
    learn(&mut trainer, SCANDINAVIAN[1]);
    assert_eq!(progress(&trainer), (2, 5, learn_next(SCANDINAVIAN[2])));

    for line in &SCANDINAVIAN[2..] {
        learn(&mut trainer, line);
    }
    assert_eq!(progress(&trainer), (5, 5, TrainNext::Practice));
}

#[test]
fn the_amount_decides_how_many_lines() {
    let mut trainer = trainer();
    assert!(choose(&mut trainer, &opening("scandinavian-defense")));
    trainer.set_amount(Amount::Everything).unwrap();
    let lines = trainer.opening("scandinavian-defense").unwrap().lines.len();
    assert!(lines > 5);
    assert_eq!(progress(&trainer).1, lines);
}

#[test]
fn an_opening_without_suggested_lines_can_be_trained() {
    let mut trainer = trainer_with_unsuggested_opening();
    assert!(choose(&mut trainer, &opening("e4 a5 d4")));
    assert_eq!(progress(&trainer), (0, 0, TrainNext::Practice));
}

/// One Fork Exercise per id, all the same.
fn trainer_with_forks(ids: &[&str]) -> Trainer {
    let rows: String = ids
        .iter()
        .map(|id| {
            format!("{id},r3k3/pp3ppp/3b4/3N4/8/8/PP3PPP/5RK1 b - - 0 1,d6c5 d5c7 e8d7 c7a8\n")
        })
        .collect();
    let content = Content {
        exercises: &[ExerciseFile {
            motif: Motif::Fork,
            level: Level::Beginner,
            rows: &rows,
        }],
        ..Content::default()
    };
    Trainer::with_content(environment(":memory:"), content).unwrap()
}

fn solve_fork(trainer: &mut Trainer, is_missed: bool) {
    trainer.start_exercises(Some(Motif::Fork)).unwrap().unwrap();
    if is_missed {
        trainer.play_exercise_move("f1", "e1", 0).unwrap();
    }
    trainer.play_exercise_move("d5", "c7", 0).unwrap();
    trainer.play_exercise_reply().unwrap();
    trainer.play_exercise_move("c7", "a8", 0).unwrap();
}

#[test]
fn a_motif_in_focus_shows_its_exercises() {
    let mut trainer = trainer_with_forks(&["a", "b"]);
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    let next = |is_started| TrainNext::Exercises { is_started };
    assert_eq!(progress(&trainer), (0, 2, next(false)));

    solve_fork(&mut trainer, false);
    assert_eq!(progress(&trainer), (1, 2, next(true)));
}

#[test]
fn a_motif_with_nothing_to_ask_says_when() {
    let mut trainer = trainer_with_forks(&["a"]);
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    solve_fork(&mut trainer, true);
    assert_eq!(
        progress(&trainer),
        (0, 1, TrainNext::Returns { in_days: 1 })
    );
}

#[test]
fn from_your_games_without_exercises_says_so() {
    let mut trainer = trainer();
    assert!(choose(&mut trainer, &motif(Motif::YourGames)));
    assert_eq!(progress(&trainer), (0, 0, TrainNext::NoExercises));
}

#[test]
fn learn_follows_the_focus() {
    let mut trainer = trainer();
    let course = suggestion(&trainer);
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    assert_eq!(suggestion(&trainer), course);

    assert!(choose(&mut trainer, &opening("scandinavian-defense")));
    assert!(choose(&mut trainer, &opening("london-system")));
    assert_eq!(suggestion(&trainer).as_deref(), Some(SCANDINAVIAN[0]));

    for line in SCANDINAVIAN {
        learn(&mut trainer, line);
    }
    let next = suggestion(&trainer).unwrap();
    assert!(next.starts_with("london-"), "{next}");
}

#[test]
fn learn_skips_what_is_turned_down() {
    let mut trainer = trainer_with_shared_place();
    assert_eq!(suggestion(&trainer).as_deref(), Some("knight"));
    // The other Opening in the same place is still suggested.
    let down = |trainer: &mut Trainer, id| trainer.turn_down(&opening(id)).unwrap();
    down(&mut trainer, "e4 e5 Nf3 Nc6 Bc4");
    assert_eq!(suggestion(&trainer).as_deref(), Some("queen-side"));
    down(&mut trainer, "e4 c5 Nf3");
    assert_eq!(suggestion(&trainer).as_deref(), Some("reply"));
    down(&mut trainer, "d4 d5");
    assert_eq!(suggestion(&trainer), None);
}
