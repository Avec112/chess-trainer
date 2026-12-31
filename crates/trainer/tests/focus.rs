//! What the player focuses on, and what is turned down.

mod common;

use std::path::{Path, PathBuf};

use common::{
    Calendar, back_to_0_6_0, check, environment, fetched_game, learn, trainer,
    trainer_with_shared_place, trainer_with_unsuggested_opening,
};
use jiff::{SignedDuration, Timestamp};
use trainer::{
    Account, Amount, Content, Environment, ExerciseFile, FetchedGame, FocusChoices, FocusItem,
    Gain, GamesNeeded, InFocus, Level, MOST_CHOSEN, Motif, Reason, Recommended, Side, Site, Speed,
    TrainNext, TrainedIn, Trainer, TrainerError, TurningPoint,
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
fn what_is_turned_down_is_in_the_order_turned_down() {
    let mut trainer = trainer();
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    let down = |trainer: &mut Trainer, it| trainer.turn_down(&motif(it)).unwrap();
    let turned_down = |trainer: &Trainer| trainer.focus().unwrap().turned_down;
    down(&mut trainer, Motif::Pin);
    down(&mut trainer, Motif::Skewer);
    down(&mut trainer, Motif::Pin);
    assert_eq!(turned_down(&trainer), [Motif::Pin, Motif::Skewer].map(row));
    // Chosen before the others were turned down.
    down(&mut trainer, Motif::Fork);
    assert_eq!(
        turned_down(&trainer),
        [Motif::Pin, Motif::Skewer, Motif::Fork].map(row)
    );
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

    // In the order chosen, not the order of the rows.
    assert!(choose(&mut trainer, &opening("italian-game")));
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
    with_forks(environment(":memory:"), ids)
}

fn with_forks<S: AsRef<str>>(environment: Environment, ids: &[S]) -> Trainer {
    let rows: String = ids
        .iter()
        .map(|id| {
            let id = id.as_ref();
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
    Trainer::with_content(environment, content).unwrap()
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

/// The Side of the player and the moves.
type Moves = (Side, &'static str);

const CARO_KANN: Moves = (Side::Black, "e4 c6 d4 d5");
const CARO_KANN_LEFT: Moves = (Side::Black, "e4 c6 d4 a5");
const FRENCH_LEFT: Moves = (Side::Black, "e4 e6 d4 a5");
/// In no Opening, and without a name.
const OTHER: Moves = (Side::White, "h4 d5 h5 Nf6");

const BEFORE: &str = "2026-01-10T00:00:00Z";
const SINCE: &str = "2026-01-30T00:00:00Z";

/// So many games of each kind, one each hour from `first`.
fn games(first: &str, kinds: &[(usize, Moves)]) -> Vec<FetchedGame> {
    let first: Timestamp = first.parse().unwrap();
    let kinds = kinds.iter().flat_map(|&(times, it)| vec![it; times]);
    let games = (0..).zip(kinds).map(|(hour, (side, moves))| {
        let ended_at = first + SignedDuration::from_hours(hour);
        FetchedGame {
            side,
            moves: moves.into(),
            ..fetched_game(Speed::Rapid, &ended_at.to_string())
        }
    });
    games.collect()
}

/// Only once, since it is too early to check again.
fn play(trainer: &mut Trainer, games: Vec<FetchedGame>) {
    let account = Account::new(Site::Lichess, "zoe").unwrap();
    trainer.add_account(&account).unwrap();
    check(trainer, &account, games);
}

/// The player begins today, 2026-01-30.
fn trainer_in_january() -> Trainer {
    Calendar::starting_in_january().open(Path::new(":memory:"))
}

/// Goes through three games, each with these chances missed.
fn miss(trainer: &mut Trainer, gains: &[Gain]) {
    let account = Account::new(Site::Lichess, "zoe").unwrap();
    trainer.add_account(&account).unwrap();
    let point = |&gain| TurningPoint {
        move_number: 1,
        start: String::new(),
        opponent_move: None,
        played: String::new(),
        best_line: vec![],
        answer_line: vec![],
        chance_before: 90,
        chance_after: 50,
        score_before: None,
        score_after: None,
        missed: true,
        gain: Some(gain),
        exercise: None,
    };
    let points: Vec<_> = gains.iter().map(point).collect();
    for game in games(BEFORE, &[(3, OTHER)]) {
        trainer
            .save_gone_through(&account, game.ended_at, Speed::Rapid, &points)
            .unwrap();
    }
}

fn shipped_ids(motif: Motif, level: &str) -> Vec<String> {
    let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/../../content/exercises");
    let rows = std::fs::read_to_string(format!("{folder}/{}-{level}.csv", motif.name())).unwrap();
    let id = |row: &str| row.split(',').next().unwrap().to_owned();
    rows.lines().map(id).collect()
}

/// Tries these Exercises in order, the first `right` of them right.
fn try_ids(saved: &Saved, motif: Motif, ids: &[String], right: usize) {
    let connection = saved.connection();
    for (number, id) in ids.iter().enumerate() {
        connection
            .execute(
                "INSERT INTO exercise_try (exercise_id, motif, tried_on, is_right, millis)
                 VALUES (?1, ?2, '2026-01-30', ?3, 1000)",
                (id, motif.name(), number < right),
            )
            .unwrap();
    }
}

fn try_shipped(saved: &Saved, motif: Motif, right: usize, count: usize) {
    try_ids(
        saved,
        motif,
        &shipped_ids(motif, "beginner")[..count],
        right,
    );
}

fn recommended(trainer: &Trainer) -> Vec<Recommended> {
    trainer.dashboard().unwrap().focus.recommended
}

/// The ids of the Openings and the names of the Motifs.
fn names(trainer: &Trainer) -> Vec<String> {
    let name = |it: Recommended| match it.what {
        TrainedIn::Opening { id, .. } => id,
        TrainedIn::Motif { motif } => motif.name().into(),
    };
    recommended(trainer).into_iter().map(name).collect()
}

fn reason(trainer: &Trainer, name: &str) -> Option<Reason> {
    let place = names(trainer).iter().position(|it| it == name)?;
    Some(recommended(trainer).remove(place).reason)
}

const CARO: &str = "caro-kann-defense";
const FRENCH: &str = "french-defense";

#[test]
fn the_opening_left_most_is_recommended() {
    let caro_kann = |left, stayed| {
        let mut trainer = trainer_in_january();
        let kinds = [(left, CARO_KANN_LEFT), (stayed, CARO_KANN), (20, OTHER)];
        play(&mut trainer, games(BEFORE, &kinds));
        reason(&trainer, CARO)
    };
    let left_the_lines = |left, games| {
        Some(Reason::LeftTheLines {
            left,
            games,
            since_began: false,
        })
    };
    assert_eq!(caro_kann(2, 3), left_the_lines(2, 5));
    assert_eq!(caro_kann(1, 4), None);
    assert_eq!(caro_kann(4, 0), None);

    let mut trainer = trainer_in_january();
    let kinds = [
        (5, FRENCH_LEFT),
        (2, CARO_KANN_LEFT),
        (4, CARO_KANN),
        (9, OTHER),
    ];
    play(&mut trainer, games(BEFORE, &kinds));
    assert_eq!(names(&trainer), [CARO, "italian-game", FRENCH]);
    let first = recommended(&trainer).remove(0);
    // The same as when it is chosen.
    assert!(choose(&mut trainer, &opening(CARO)));
    assert_eq!(first.next, in_focus(&trainer)[0].next);
}

#[test]
fn an_opening_outside_the_five_most_played_can_be_recommended() {
    let mut trainer = trainer_in_january();
    let kinds = [
        (6, (Side::White, "e4 e5 Nf3 Nc6 Bc4 Bc5")),
        (6, (Side::White, "e4 e5 Nf3 Nc6 Bb5 a6")),
        (6, (Side::White, "c4 e5 Nc3 Nf6")),
        (6, (Side::Black, "e4 e6 d4 d5")),
        (6, (Side::Black, "d4 f5 c4 Nf6")),
        (5, CARO_KANN_LEFT),
    ];
    play(&mut trainer, games(BEFORE, &kinds));
    let dashboard = trainer.dashboard().unwrap();
    let charts = dashboard.shown.unwrap().all;
    assert_eq!(charts.openings.len(), 5);
    assert!(charts.openings.iter().all(|it| it.games == 6));
    assert_eq!(names(&trainer)[0], CARO);
}

#[test]
fn openings_the_app_lacks_are_not_recommended() {
    let mut trainer = trainer_in_january();
    let mut games = games(BEFORE, &[(24, OTHER), (5, CARO_KANN_LEFT)]);
    for (number, game) in games.iter_mut().take(24).enumerate() {
        game.opening = Some(format!("Unknown {}", number % 4));
    }
    play(&mut trainer, games);
    // Your Games gives advice about three of them, and has no room for more.
    let advice = trainer.your_games().unwrap().report.advice;
    assert!(advice.len() == 3 && !format!("{advice:?}").contains(CARO));
    assert_eq!(names(&trainer), [CARO, "italian-game"]);
}

#[test]
fn it_takes_20_games_to_steer() {
    let needed = |trainer: &Trainer| trainer.dashboard().unwrap().focus.games_needed;
    let have = |have| Some(GamesNeeded { have, need: 20 });
    assert_eq!(needed(&trainer()), have(0));

    let with = |others| {
        let mut trainer = trainer_in_january();
        play(
            &mut trainer,
            games(BEFORE, &[(5, CARO_KANN_LEFT), (others, OTHER)]),
        );
        (needed(&trainer), reason(&trainer, CARO).is_some())
    };
    assert_eq!(with(14), (have(19), false));
    assert_eq!(with(15), (None, true));
}

#[test]
fn the_games_since_the_player_began_come_first() {
    let first = |others_since| {
        let mut trainer = trainer_in_january();
        let mut all = games(BEFORE, &[(6, FRENCH_LEFT)]);
        let since = [(5, CARO_KANN_LEFT), (others_since, OTHER)];
        all.extend(games(SINCE, &since));
        play(&mut trainer, all);
        let first = names(&trainer).remove(0);
        (first, recommended(&trainer).remove(0).reason)
    };
    let left = |count, since_began| Reason::LeftTheLines {
        left: count,
        games: count,
        since_began,
    };
    assert_eq!(first(14), (FRENCH.into(), left(6, false)));
    assert_eq!(first(15), (CARO.into(), left(5, true)));
}

#[test]
fn what_comes_back_is_recommended() {
    let mut trainer = trainer_in_january();
    assert_eq!(names(&trainer), ["italian-game"]);
    miss(&mut trainer, &[Gain::Fork]);
    assert_eq!(names(&trainer), ["fork", "italian-game"]);
    let expected = Recommended {
        what: row(Motif::Fork),
        next: TrainNext::Exercises { is_started: false },
        reason: Reason::ComesBack {
            gain: Gain::Fork,
            missed: true,
            games: 3,
            of_games: 3,
        },
    };
    assert_eq!(recommended(&trainer)[0], expected);
}

#[test]
fn what_is_chosen_keeps_its_reason() {
    let saved = Saved::new();
    let mut trainer = saved.open();
    play_two_often_left(&mut trainer);
    miss(&mut trainer, &[Gain::Fork]);
    try_shipped(&saved, Motif::Pin, 18, 20);
    let why = [CARO, "fork"].map(|name| reason(&trainer, name));
    assert!(why.iter().all(Option::is_some));

    let reasons = |trainer: &Trainer| -> Vec<_> {
        let chosen = in_focus(trainer).into_iter();
        chosen.map(|it| it.reason).collect()
    };
    assert!(choose(&mut trainer, &opening(CARO)));
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    assert_eq!(reasons(&trainer), why);

    // Not weak, but still what the training says. Nothing is said of the last.
    trainer.forget_focus(&opening(CARO)).unwrap();
    trainer.forget_focus(&motif(Motif::Fork)).unwrap();
    assert!(choose(&mut trainer, &motif(Motif::Pin)));
    assert!(choose(&mut trainer, &opening("italian-game")));
    let share = Reason::RightFirstTime { right: 18, of: 20 };
    assert_eq!(reasons(&trainer), [Some(share), None]);
}

#[test]
fn a_motif_without_exercises_is_not_recommended() {
    let mut trainer = trainer_in_january();
    // It is trained with Turning points from your games, and none of these is an Exercise.
    miss(&mut trainer, &[Gain::Piece, Gain::Pin]);
    let advice = trainer.turning_points().unwrap().advice;
    assert!(advice.iter().any(|it| it.train == Motif::YourGames));
    assert_eq!(names(&trainer), ["pin", "italian-game"]);
}

#[test]
fn a_weak_motif_is_recommended() {
    let fork = |right, count, gains: &[Gain]| {
        let saved = Saved::new();
        let mut trainer = saved.open();
        miss(&mut trainer, gains);
        try_shipped(&saved, Motif::Fork, right, count);
        reason(&trainer, "fork")
    };
    let share = |right| Some(Reason::RightFirstTime { right, of: 20 });
    let pin = [Gain::Pin];
    assert_eq!(fork(13, 20, &pin), share(13));
    assert_eq!(fork(14, 20, &pin), None);
    assert_eq!(fork(14, 20, &[]), share(14));
    assert_eq!(fork(13, 19, &pin), None);
    assert_eq!(fork(13, 19, &[]), None);
}

#[test]
fn the_weakest_motif_comes_first() {
    let saved = Saved::new();
    let trainer = saved.open();
    try_shipped(&saved, Motif::Fork, 13, 20);
    try_shipped(&saved, Motif::Skewer, 12, 20);
    try_shipped(&saved, Motif::Pin, 12, 20);
    assert_eq!(names(&trainer), ["pin", "italian-game", "skewer"]);
}

#[test]
fn only_the_latest_20_first_tries_count() {
    let saved = Saved::new();
    let ids: Vec<_> = (0..40).map(|id| id.to_string()).collect();
    let trainer = with_forks(saved.calendar.environment(&saved.database), &ids);
    let share = |right| Some(Reason::RightFirstTime { right, of: 20 });
    try_ids(&saved, Motif::Fork, &ids[..20], 0);
    assert_eq!(reason(&trainer, "fork"), share(0));
    // They return, and are right.
    try_ids(&saved, Motif::Fork, &ids[..20], 20);
    assert_eq!(reason(&trainer, "fork"), share(0));
    try_ids(&saved, Motif::Fork, &ids[20..], 20);
    assert_eq!(reason(&trainer, "fork"), share(20));
}

#[test]
fn exercises_of_another_level_do_not_make_a_motif_weak() {
    let saved = Saved::new();
    let mut trainer = saved.open();
    let ids = shipped_ids(Motif::Fork, "improving");
    try_ids(&saved, Motif::Fork, &ids[..20], 0);
    assert_eq!(reason(&trainer, "fork"), None);
    trainer.set_level(Level::Improving).unwrap();
    assert!(reason(&trainer, "fork").is_some());
}

/// The Caro-Kann and the French are often left.
fn play_two_often_left(trainer: &mut Trainer) {
    let kinds = [(6, CARO_KANN_LEFT), (5, FRENCH_LEFT), (9, OTHER)];
    play(trainer, games(BEFORE, &kinds));
}

#[test]
fn there_is_a_motif_among_them_when_there_is_enough_data() {
    let saved = Saved::new();
    let mut trainer = saved.open();
    play_two_often_left(&mut trainer);
    try_shipped(&saved, Motif::Fork, 18, 20);
    assert_eq!(names(&trainer), [CARO, "fork", "italian-game"]);
    assert!(choose(&mut trainer, &motif(Motif::Skewer)));
    assert_eq!(names(&trainer), [CARO, "fork"]);
}

#[test]
fn one_of_each_comes_before_a_second() {
    let saved = Saved::new();
    let mut trainer = saved.open();
    play_two_often_left(&mut trainer);
    miss(&mut trainer, &[Gain::Pin, Gain::Skewer]);
    try_shipped(&saved, Motif::Fork, 10, 20);
    assert_eq!(names(&trainer), [CARO, "pin", "fork"]);
}

#[test]
fn the_same_from_two_rules_counts_once() {
    let saved = Saved::new();
    let mut trainer = saved.open();
    miss(&mut trainer, &[Gain::Pin]);
    try_shipped(&saved, Motif::Pin, 5, 20);
    try_shipped(&saved, Motif::Fork, 10, 20);
    assert_eq!(names(&trainer), ["pin", "fork", "italian-game"]);
    let first = reason(&trainer, "pin");
    assert!(matches!(first, Some(Reason::ComesBack { .. })));
}

#[test]
fn a_second_round_follows_when_the_course_gives_nothing() {
    let mut trainer = trainer_in_january();
    play_two_often_left(&mut trainer);
    miss(&mut trainer, &[Gain::Pin, Gain::Skewer]);
    // Nothing left to learn: the French is learned, and the rest is turned down.
    for it in trainer.openings().unwrap() {
        if it.id != CARO && it.id != FRENCH {
            trainer.turn_down(&opening(&it.id)).unwrap();
        }
    }
    for line in trainer.opening(FRENCH).unwrap().lines.clone() {
        learn(&mut trainer, &line.id);
    }
    assert_eq!(names(&trainer), [CARO, "pin", FRENCH]);
    let second = reason(&trainer, FRENCH);
    assert!(matches!(second, Some(Reason::LeftTheLines { .. })));

    // Without a second Opening, the second that comes back is there.
    trainer.turn_down(&opening(FRENCH)).unwrap();
    assert_eq!(names(&trainer), [CARO, "pin", "skewer"]);
}

#[test]
fn a_motif_that_is_not_weak_stands_in_for_what_is_decided_on() {
    let saved = Saved::new();
    let mut trainer = saved.open();
    miss(&mut trainer, &[Gain::Pin, Gain::Skewer]);
    try_shipped(&saved, Motif::Fork, 18, 20);
    assert!(choose(&mut trainer, &motif(Motif::Pin)));
    trainer.turn_down(&motif(Motif::Skewer)).unwrap();
    assert_eq!(names(&trainer), ["fork", "italian-game"]);
}

#[test]
fn two_are_recommended_when_something_is_chosen() {
    let mut trainer = trainer_in_january();
    play_two_often_left(&mut trainer);
    assert_eq!(names(&trainer), [CARO, "italian-game", FRENCH]);
    assert!(choose(&mut trainer, &motif(Motif::Fork)));
    assert_eq!(names(&trainer), [CARO, "italian-game"]);
    trainer.forget_focus(&motif(Motif::Fork)).unwrap();
    assert_eq!(names(&trainer).len(), 3);
}

#[test]
fn what_is_chosen_or_turned_down_is_not_recommended() {
    let mut trainer = trainer_in_january();
    play_two_often_left(&mut trainer);
    miss(&mut trainer, &[Gain::Fork, Gain::Pin]);
    assert_eq!(names(&trainer), [CARO, "fork", "italian-game"]);

    trainer.turn_down(&opening(CARO)).unwrap();
    trainer.turn_down(&motif(Motif::Fork)).unwrap();
    assert_eq!(names(&trainer), [FRENCH, "pin", "italian-game"]);

    assert!(choose(&mut trainer, &opening(FRENCH)));
    assert!(choose(&mut trainer, &motif(Motif::Pin)));
    assert_eq!(names(&trainer), ["italian-game"]);

    for item in [opening(FRENCH), motif(Motif::Pin)] {
        trainer.forget_focus(&item).unwrap();
    }
    assert_eq!(names(&trainer), [FRENCH, "pin", "italian-game"]);
}

#[test]
fn the_course_gives_one_and_goes_on_after_it() {
    let mut trainer = trainer();
    let expected = Recommended {
        what: italian(),
        next: learn_next(&suggestion(&trainer).unwrap()),
        reason: Reason::Course,
    };
    assert_eq!(recommended(&trainer), [expected]);

    let course = [
        "italian-game",
        "e4-other-replies",
        "scandinavian-defense",
        "queens-pawn-game",
    ];
    for id in course {
        assert_eq!(recommended(&trainer)[0].reason, Reason::Course);
        trainer.turn_down(&opening(id)).unwrap();
    }
    let [next] = &recommended(&trainer)[..] else {
        panic!("not one");
    };
    assert_eq!(next.reason, Reason::NextOpening);
    assert_eq!(next.next, learn_next(&suggestion(&trainer).unwrap()));
}

#[test]
fn nothing_is_left_to_recommend() {
    let mut trainer = trainer();
    for it in trainer.openings().unwrap() {
        trainer.turn_down(&opening(&it.id)).unwrap();
    }
    assert_eq!(recommended(&trainer), []);
}
