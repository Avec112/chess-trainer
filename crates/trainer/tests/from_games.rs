//! Where the player's own games leave the Lines of an Opening.

mod common;

use std::path::{Path, PathBuf};

use common::{Calendar, learn, opening};
use jiff::civil::{Date, date};
use trainer::{
    Account, Content, Game, GameResult, LeftPosition, Period, Side, Site, Trainer, Turn,
};

const LINE: &str = "e4 e5 Nf3 Nc6 Bc4 Bc5 c3";

/// Leaves at move 2, where the Line plays Nf3.
const AT_2: &str = "e4 e5 Bc4 Nc6";
/// Leaves at move 3, where the Line plays Bc4.
const AT_3: &str = "e4 e5 Nf3 Nc6 Bb5 a6";

const BEFORE: Date = date(2026, 1, 29);
const SAME_DAY: Date = date(2026, 1, 30);
const DAY_AFTER: Date = date(2026, 1, 31);

struct Setup {
    calendar: Calendar,
    _folder: tempfile::TempDir,
    database: PathBuf,
}

impl Setup {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self {
            calendar: Calendar::starting_in_january(),
            database: folder.path().join("progress.sqlite"),
            _folder: folder,
        }
    }

    fn open_with(&self, lines: &[(&str, &str)]) -> Trainer {
        // The id stays the same when a later version changes the moves.
        let file = opening("white", lines).replacen(lines[0].1, LINE, 1);
        let content = Content {
            openings: &[&file],
            ..Content::default()
        };
        let mut trainer =
            Trainer::with_content(self.calendar.environment(&self.database), content).unwrap();
        trainer.add_account(&account("zoe")).unwrap();
        // Most games here have no month.
        trainer.set_games_period(Period::All).unwrap();
        trainer
    }

    fn open(&self) -> Trainer {
        self.open_with(&[(LINE, LINE)])
    }
}

fn account(name: &str) -> Account {
    Account::new(Site::Lichess, name).unwrap()
}

fn save(trainer: &mut Trainer, name: &str, games: &[(usize, &str, Option<Date>)]) {
    let games = games.iter().flat_map(|&(times, moves, played_on)| {
        let game = Game {
            side: Side::White,
            moves,
            opening: None,
            result: GameResult::Won,
            played_on,
        };
        std::iter::repeat_n(game, times)
    });
    let counts = trainer.count_games(games);
    trainer.save_game_counts(&account(name), &counts).unwrap();
}

fn rows(trainer: &Trainer) -> Vec<LeftPosition> {
    trainer.from_games(LINE).unwrap().positions
}

type Row = (usize, Vec<(String, u32)>, String, bool);

/// Move number, what was played how often, the Line's move and whether it is Learned.
fn seen(trainer: &Trainer) -> Vec<Row> {
    rows(trainer)
        .into_iter()
        .map(|row| {
            let played = row.played.into_iter().map(|it| (it.san, it.games));
            (
                row.move_number,
                played.collect(),
                row.line_move,
                row.learned,
            )
        })
        .collect()
}

fn row(number: usize, played: &[(&str, u32)], line_move: &str, learned: bool) -> Row {
    let played = played.iter().map(|&(san, games)| (san.into(), games));
    (number, played.collect(), line_move.into(), learned)
}

fn query(database: &Path, sql: &str) -> Vec<(String, u32, u32, u32)> {
    let database = rusqlite::Connection::open(database).unwrap();
    let mut query = database.prepare(sql).unwrap();
    query
        .query_map((), |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[test]
fn the_position_and_the_move_played_instead_are_counted() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    save(
        &mut trainer,
        "zoe",
        &[
            (3, AT_3, None),
            (1, "e4 e5 Nf3 Nc6 d3 a6", None),
            (2, AT_2, None),
            (5, "e4 e5 Nf3 Nc6 Bc4 Bc5", None),
        ],
    );
    assert_eq!(
        seen(&trainer),
        [
            row(3, &[("Bb5", 3), ("d3", 1)], "Bc4", false),
            row(2, &[("Bc4", 2)], "Nf3", false),
        ]
    );
    let first = &rows(&trainer)[0];
    assert_eq!((first.line.as_str(), first.step), (LINE, 4));
    assert_eq!(
        trainer.from_games(LINE).unwrap().looked_up_days_ago,
        Some(0)
    );

    let sql = "SELECT move, games, after_learning, reached FROM game_departure ORDER BY move";
    assert_eq!(
        query(&setup.database, sql),
        [
            ("Bb5".into(), 3, 0, 9),
            ("Bc4".into(), 2, 0, 11),
            ("d3".into(), 1, 0, 9),
        ]
    );
}

#[test]
fn a_game_the_opponent_leaves_gives_no_row() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    save(&mut trainer, "zoe", &[(5, "e4 e5 Nf3 d6 d4", None)]);
    assert_eq!(seen(&trainer), []);
}

#[test]
fn once_may_be_chance_and_only_three_positions_are_shown() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    save(&mut trainer, "zoe", &[(1, AT_3, None)]);
    assert_eq!(seen(&trainer), []);

    save(
        &mut trainer,
        "zoe",
        &[
            (2, AT_2, None),
            (3, AT_3, None),
            (4, "e4 e5 Nf3 Nc6 Bc4 Bc5 d3 d6", None),
            (5, "e4 c5 Nf3 d6", None),
        ],
    );
    let numbers: Vec<_> = seen(&trainer).iter().map(|row| row.0).collect();
    assert_eq!(numbers, [4, 3, 2]);
}

#[test]
fn a_learned_position_counts_only_games_from_a_later_day() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    learn(&mut trainer, LINE);
    setup.calendar.advance(2);
    save(
        &mut trainer,
        "zoe",
        &[
            (2, AT_3, Some(BEFORE)),
            (2, AT_3, Some(SAME_DAY)),
            (2, AT_3, None),
        ],
    );
    assert_eq!(seen(&trainer), []);

    save(
        &mut trainer,
        "zoe",
        &[(2, AT_3, Some(SAME_DAY)), (2, AT_3, Some(DAY_AFTER))],
    );
    assert_eq!(seen(&trainer), [row(3, &[("Bb5", 2)], "Bc4", true)]);
}

#[test]
fn a_line_learned_in_part_covers_only_that_part() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    learn(&mut trainer, LINE);
    rusqlite::Connection::open(&setup.database)
        .unwrap()
        .execute("UPDATE learned_line SET learned_to = 3", ())
        .unwrap();
    setup.calendar.advance(1);
    save(
        &mut trainer,
        "zoe",
        &[
            (2, AT_2, Some(DAY_AFTER)),
            (1, AT_2, Some(SAME_DAY)),
            (3, AT_3, Some(SAME_DAY)),
        ],
    );
    assert_eq!(
        seen(&trainer),
        [
            row(3, &[("Bb5", 3)], "Bc4", false),
            row(2, &[("Bc4", 2)], "Nf3", true),
        ]
    );
}

#[test]
fn accounts_are_added_up_and_kept_over_a_restart() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    trainer.add_account(&account("adam")).unwrap();
    save(&mut trainer, "zoe", &[(1, AT_3, None)]);
    save(&mut trainer, "adam", &[(1, AT_3, None)]);
    drop(trainer);
    setup.calendar.advance(2);
    let mut trainer = setup.open();
    assert_eq!(seen(&trainer), [row(3, &[("Bb5", 2)], "Bc4", false)]);
    assert_eq!(
        trainer.from_games(LINE).unwrap().looked_up_days_ago,
        Some(2)
    );

    save(&mut trainer, "zoe", &[(4, AT_3, None)]);
    assert_eq!(seen(&trainer), [row(3, &[("Bb5", 5)], "Bc4", false)]);
    trainer.remove_account(&account("zoe")).unwrap();
    assert_eq!(seen(&trainer), []);
    save(&mut trainer, "adam", &[(2, AT_2, None)]);
    assert_eq!(seen(&trainer), [row(2, &[("Bc4", 2)], "Nf3", false)]);
}

#[test]
fn a_reset_forgets_which_games_came_after_learning() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    learn(&mut trainer, LINE);
    setup.calendar.advance(1);
    save(&mut trainer, "zoe", &[(2, AT_3, Some(DAY_AFTER))]);
    trainer.reset_progress().unwrap();
    assert_eq!(seen(&trainer), [row(3, &[("Bb5", 2)], "Bc4", false)]);
    learn(&mut trainer, LINE);
    assert_eq!(seen(&trainer), []);
}

#[test]
fn a_move_that_is_now_in_a_line_and_a_position_that_is_not_are_left_out() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    save(&mut trainer, "zoe", &[(2, AT_3, None), (2, AT_2, None)]);
    drop(trainer);

    let trainer = setup.open_with(&[(LINE, "e4 e5 Nf3 Nc6 Bb5")]);
    assert_eq!(seen(&trainer), [row(2, &[("Bc4", 2)], "Nf3", false)]);
    drop(trainer);

    let trainer = setup.open_with(&[(LINE, "e4 c5 Nf3")]);
    assert_eq!(seen(&trainer), []);
}

#[test]
fn the_shown_learned_positions_are_asked_as_snapshots() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    assert_eq!(trainer.start_snapshots_from_games(LINE).unwrap(), None);
    learn(&mut trainer, LINE);
    setup.calendar.advance(1);
    save(&mut trainer, "zoe", &[(2, AT_3, Some(DAY_AFTER))]);

    let view = trainer.start_snapshots_from_games(LINE).unwrap().unwrap();
    let progress = view.snapshot.unwrap();
    assert_eq!((view.step, view.turn, progress.total), (4, Turn::Player, 1));
    assert!(!progress.opening_is_secret);
}

#[test]
fn only_games_of_the_used_period_give_rows() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    trainer.set_games_period(Period::default()).unwrap();
    save(
        &mut trainer,
        "zoe",
        &[
            (18, AT_2, Some(date(2025, 6, 1))),
            (3, AT_3, Some(date(2026, 1, 1))),
            (4, AT_3, None),
        ],
    );
    // 3 games in the last 3 months are too few, so 12 months are used.
    let found = trainer.from_games(LINE).unwrap();
    assert_eq!(found.used_period, Period::LastTwelveMonths);
    assert_eq!(
        seen(&trainer),
        [
            row(2, &[("Bc4", 18)], "Nf3", false),
            row(3, &[("Bb5", 3)], "Bc4", false),
        ]
    );

    save(
        &mut trainer,
        "zoe",
        &[
            (2, AT_2, Some(date(2025, 6, 1))),
            (20, AT_3, Some(date(2026, 1, 1))),
        ],
    );
    assert_eq!(seen(&trainer), [row(3, &[("Bb5", 20)], "Bc4", false)]);
    trainer.set_games_period(Period::All).unwrap();
    assert_eq!(seen(&trainer).len(), 2);
}
