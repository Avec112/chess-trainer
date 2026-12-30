//! What the dashboard shows of the player's games.

mod common;

use std::path::PathBuf;

use common::{Calendar, back_to_0_6_0, check, environment, fetched_game};
use jiff::{SignedDuration, Timestamp, tz::TimeZone};
use trainer::{
    Account, Change, Ending, Environment, FetchedGame, GameCharts, GameResult, Loss, Progressed,
    RatingChange, RatingPoint, Results, ShownGames, Side, Site, Speed, Trainer,
};

fn lichess(username: &str) -> Account {
    Account::new(Site::Lichess, username).unwrap()
}

struct Setup {
    _folder: tempfile::TempDir,
    database: PathBuf,
    calendar: Calendar,
}

impl Setup {
    fn new() -> Self {
        let folder = tempfile::tempdir().unwrap();
        Self {
            database: folder.path().join("progress.sqlite"),
            calendar: Calendar::starting_in_january(),
            _folder: folder,
        }
    }

    /// Today is 2026-01-30, and the player begins.
    fn open(&self) -> Trainer {
        self.calendar.open(&self.database)
    }
}

/// So many games, one each hour from `first`.
fn hourly(speed: Speed, count: i64, first: &str) -> Vec<FetchedGame> {
    let first: Timestamp = first.parse().unwrap();
    (0..count)
        .map(|hour| {
            fetched_game(
                speed,
                &(first + SignedDuration::from_hours(hour)).to_string(),
            )
        })
        .collect()
}

fn rated(ended_at: &str, rating: u32) -> FetchedGame {
    FetchedGame {
        rating: Some(rating),
        ..fetched_game(Speed::Rapid, ended_at)
    }
}

fn shown_games(trainer: &Trainer) -> ShownGames {
    trainer.dashboard().unwrap().shown.unwrap()
}

fn shown(trainer: &Trainer) -> (Account, Option<Speed>) {
    let shown = shown_games(trainer);
    (shown.account, shown.speed)
}

fn point(day: &str, rating: u32) -> RatingPoint {
    RatingPoint {
        day: day.into(),
        rating,
    }
}

#[test]
fn without_an_account_there_are_no_games_to_show() {
    let setup = Setup::new();
    drop(setup.open());
    setup.calendar.advance(3);
    let dashboard = setup.open().dashboard().unwrap();
    assert_eq!(dashboard.shown, None);
    assert_eq!(dashboard.accounts, []);
    assert_eq!(dashboard.began_on, "2026-01-30");
    assert_eq!(dashboard.today, "2026-02-02");
}

#[test]
fn without_games_the_first_account_is_shown() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    let expected = ShownGames {
        account: zoe,
        speed: None,
        speeds: vec![],
        answer: None,
        rating: None,
        ratings: vec![],
        ratings_from: "2025-07-30".into(),
        since: None,
        all: GameCharts {
            games: 0,
            openings: vec![],
            other: None,
            losses: vec![],
        },
    };
    let dashboard = trainer.dashboard().unwrap();
    assert_eq!(dashboard.shown, Some(expected));
    assert_eq!(dashboard.accounts, trainer.your_games().unwrap().accounts);
}

#[test]
fn the_pair_with_the_most_games_of_the_last_year_is_shown_first() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    let blitz = hourly(Speed::Blitz, 5, "2026-01-20T10:00:00Z");
    check(&mut trainer, &zoe, blitz);
    assert_eq!(shown(&trainer), (zoe.clone(), Some(Speed::Blitz)));

    setup.calendar.advance(730);
    let rapid = hourly(Speed::Rapid, 3, "2028-01-20T10:00:00Z");
    check(&mut trainer, &adam, rapid);
    check(
        &mut trainer,
        &zoe,
        hourly(Speed::Bullet, 2, "2028-01-20T10:00:00Z"),
    );
    assert_eq!(shown(&trainer), (adam, Some(Speed::Rapid)));

    // Without any in the last year, all count.
    setup.calendar.advance(730);
    assert_eq!(shown(&trainer), (zoe, Some(Speed::Blitz)));
    let speeds = shown_games(&trainer).speeds;
    assert_eq!(speeds, [Speed::Bullet, Speed::Blitz]);
}

#[test]
fn the_choice_is_remembered() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    let mut games = hourly(Speed::Blitz, 1, "2026-01-20T10:00:00Z");
    games.extend(hourly(Speed::Rapid, 2, "2026-01-20T10:00:00Z"));
    check(&mut trainer, &zoe, games);
    trainer.set_shown(&zoe, Some(Speed::Blitz)).unwrap();
    drop(trainer);

    let mut trainer = setup.open();
    let more = hourly(Speed::Rapid, 9, "2026-01-21T10:00:00Z");
    check(&mut trainer, &adam, more);
    assert_eq!(shown(&trainer), (zoe.clone(), Some(Speed::Blitz)));

    trainer.set_shown(&zoe, None).unwrap();
    assert_eq!(shown(&trainer), (zoe, Some(Speed::Rapid)));
    trainer.set_shown(&adam, None).unwrap();
    assert_eq!(shown(&trainer), (adam, Some(Speed::Rapid)));
}

#[test]
fn an_account_the_player_does_not_have_cannot_be_chosen() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    trainer.set_shown(&adam, None).unwrap();
    trainer.set_shown(&lichess("bob"), None).unwrap();
    assert_eq!(shown(&trainer), (adam, None));
}

/// The ids of Accounts are used again.
#[test]
fn the_choice_goes_away_with_the_account() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam, bob) = (lichess("zoe"), lichess("adam"), lichess("bob"));
    trainer.add_account(&zoe).unwrap();
    trainer.set_shown(&zoe, Some(Speed::Blitz)).unwrap();
    trainer.remove_account(&zoe).unwrap();
    assert_eq!(trainer.dashboard().unwrap().shown, None);

    trainer.add_account(&adam).unwrap();
    trainer.add_account(&bob).unwrap();
    let mut games = hourly(Speed::Blitz, 1, "2026-01-20T10:00:00Z");
    games.extend(hourly(Speed::Rapid, 2, "2026-01-20T10:00:00Z"));
    check(&mut trainer, &adam, games);
    assert_eq!(shown(&trainer), (adam, Some(Speed::Rapid)));
    let more = hourly(Speed::Rapid, 3, "2026-01-20T10:00:00Z");
    check(&mut trainer, &bob, more);
    assert_eq!(shown(&trainer), (bob, Some(Speed::Rapid)));
}

#[test]
fn a_speed_without_games_gives_way() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    let rapid = hourly(Speed::Rapid, 1, "2026-01-20T10:00:00Z");
    check(&mut trainer, &zoe, rapid);
    let blitz = hourly(Speed::Blitz, 2, "2026-01-20T10:00:00Z");
    check(&mut trainer, &adam, blitz);
    trainer.set_shown(&zoe, Some(Speed::Blitz)).unwrap();
    assert_eq!(shown(&trainer), (zoe, Some(Speed::Rapid)));
}

#[test]
fn the_rating_is_from_before_the_player_began_and_now() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    setup.calendar.advance(5);
    // The first is on the day the player began, and the last has no rating.
    let mut games = hourly(Speed::Rapid, 61, "2026-01-30T08:00:00Z");
    games[0].rating = Some(850);
    games[59].rating = Some(938);
    check(&mut trainer, &zoe, games);
    let change = |before| RatingChange {
        before,
        now: 938,
        games: 61,
    };
    assert_eq!(shown_games(&trainer).rating, Some(change(850)));

    let unrated = fetched_game(Speed::Rapid, "2026-01-29T20:00:00Z");
    let other = FetchedGame {
        rating: Some(1200),
        ..fetched_game(Speed::Blitz, "2026-01-29T21:00:00Z")
    };
    let before = vec![
        rated("2026-01-20T10:00:00Z", 900),
        rated("2026-01-29T10:00:00Z", 864),
        unrated,
        other,
    ];
    setup.calendar.advance(1);
    check(&mut trainer, &zoe, before);
    let shown = shown_games(&trainer);
    assert_eq!(shown.rating, Some(change(864)));
    assert_eq!(shown.ratings_from, "2025-07-30");
    assert_eq!(shown.ratings[0], point("2026-01-20", 900));
}

#[test]
fn a_day_has_its_last_rating() {
    let setup = Setup::new();
    let clock = setup.calendar.environment(&setup.database).clock;
    let oslo = TimeZone::get("Europe/Oslo").unwrap();
    let mut trainer = Trainer::open(Environment {
        clock: Box::new(move || clock().with_time_zone(oslo.clone())),
        ..environment(&setup.database)
    })
    .unwrap();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    let at_once = |address: &str, rating| FetchedGame {
        address: address.into(),
        ..rated("2026-01-12T10:00:00Z", rating)
    };
    let games = vec![
        rated("2026-01-09T10:00:00Z", 800),
        // 23:30 and 00:30 in Oslo.
        rated("2026-01-09T22:30:00Z", 810),
        rated("2026-01-09T23:30:00Z", 820),
        at_once("b", 830),
        at_once("a", 840),
    ];
    check(&mut trainer, &zoe, games);
    let shown = shown_games(&trainer);
    let expected = [
        point("2026-01-09", 810),
        point("2026-01-10", 820),
        point("2026-01-12", 840),
    ];
    assert_eq!(shown.ratings, expected);
    assert_eq!(shown.rating.unwrap().now, 840);
}

#[test]
fn a_database_from_0_6_0_gets_a_dashboard() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    drop(trainer);
    back_to_0_6_0(&rusqlite::Connection::open(&setup.database).unwrap());

    let mut trainer = setup.open();
    assert_eq!(shown(&trainer), (zoe.clone(), None));
    let games = hourly(Speed::Rapid, 1, "2026-01-20T10:00:00Z");
    check(&mut trainer, &zoe, games);
    trainer.set_shown(&zoe, Some(Speed::Rapid)).unwrap();
    assert_eq!(shown(&trainer), (zoe, Some(Speed::Rapid)));
}

/// Before the player began, and since.
const BEFORE: &str = "2026-01-10T00:00:00Z";
const SINCE: &str = "2026-01-30T00:00:00Z";

/// So many Rapid games from `first`, the first `wins` of them won and the rest
/// lost, against opponents rated `opponent`.
fn results(first: &str, wins: i64, games: i64, opponent: u32) -> Vec<FetchedGame> {
    let mut results = hourly(Speed::Rapid, games, first);
    for (number, game) in (0..).zip(&mut results) {
        game.result = if number < wins {
            GameResult::Won
        } else {
            GameResult::Lost
        };
        game.opponent_rating = Some(opponent);
    }
    results
}

/// What is shown when the player began on 2026-01-30 and these are the games.
fn shown_of(games: &[FetchedGame]) -> ShownGames {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    setup.calendar.advance(30);
    // One check takes less than a page of games.
    for page in games.chunks(200) {
        check(&mut trainer, &zoe, page.to_vec());
        setup.calendar.advance(1);
    }
    trainer.set_shown(&zoe, Some(Speed::Rapid)).unwrap();
    shown_games(&trainer)
}

fn answer(games: Vec<FetchedGame>) -> Progressed {
    shown_of(&games).answer.unwrap()
}

/// The word for the results before and since, each as won games of all games.
fn word(before: (i64, i64), since: (i64, i64)) -> Change {
    let mut games = results(BEFORE, before.0, before.1, 1000);
    games.extend(results(SINCE, since.0, since.1, 1000));
    match answer(games) {
        Progressed::Compared { change, .. } => change,
        other => panic!("not compared: {other:?}"),
    }
}

#[test]
fn the_word_follows_the_results() {
    let even = (50, 100);
    for (before, since, expected) in [
        (even, (62, 100), Change::Better),
        (even, (61, 100), Change::LooksBetter),
        (even, (58, 100), Change::LooksBetter),
        (even, (57, 100), Change::NoClearChange),
        (even, (43, 100), Change::NoClearChange),
        (even, (42, 100), Change::LooksLower),
        (even, (38, 100), Change::Lower),
        ((30, 30), (30, 30), Change::NoClearChange),
        ((0, 30), (30, 30), Change::Better),
    ] {
        assert_eq!(word(before, since), expected, "{before:?} then {since:?}");
    }
}

#[test]
fn the_word_does_not_follow_the_rating() {
    let mut games = results(BEFORE, 50, 100, 1000);
    let mut since = results(SINCE, 50, 100, 1000);
    games.iter_mut().for_each(|game| game.rating = Some(900));
    since.iter_mut().for_each(|game| game.rating = Some(1100));
    games.extend(since);
    let expected = Progressed::Compared {
        change: Change::NoClearChange,
        before: 100,
        since: 100,
    };
    assert_eq!(answer(games), expected);
}

#[test]
fn stronger_opponents_count() {
    let mut games = results(BEFORE, 50, 100, 1000);
    games.extend(results(SINCE, 50, 100, 1200));
    let expected = Progressed::Compared {
        change: Change::Better,
        before: 100,
        since: 100,
    };
    assert_eq!(answer(games), expected);
}

#[test]
fn it_takes_30_games_on_each_side() {
    let sides = |before, since| {
        let mut games = results(BEFORE, 0, before, 1000);
        games.extend(results(SINCE, 0, since, 1000));
        answer(games)
    };
    let too_early = Progressed::TooEarly { games: 29, of: 30 };
    assert_eq!(sides(30, 29), too_early);
    let nothing = Progressed::NothingBefore { games: 29, of: 30 };
    assert_eq!(sides(29, 30), nothing);
    assert_eq!(sides(29, 29), nothing);
    let compared = Progressed::Compared {
        change: Change::NoClearChange,
        before: 30,
        since: 30,
    };
    assert_eq!(sides(30, 30), compared);
}

#[test]
fn only_the_newest_100_count() {
    let mut games = results("2025-12-01T00:00:00Z", 0, 100, 1000);
    games.extend(results(BEFORE, 50, 100, 1000));
    games.extend(results(SINCE, 50, 100, 1000));
    let expected = Progressed::Compared {
        change: Change::NoClearChange,
        before: 100,
        since: 100,
    };
    assert_eq!(answer(games), expected);
}

#[test]
fn a_game_without_the_opponents_rating_does_not_count() {
    let mut games = results(BEFORE, 15, 30, 1000);
    games.extend(results(SINCE, 15, 30, 1000));
    games.last_mut().unwrap().opponent_rating = None;
    let expected = Progressed::TooEarly { games: 29, of: 30 };
    assert_eq!(answer(games), expected);
}

#[test]
fn a_player_who_began_before_any_game_has_nothing_to_compare_with() {
    let games = results(SINCE, 50, 100, 1000);
    let expected = Progressed::NothingBefore { games: 0, of: 30 };
    assert_eq!(answer(games), expected);
}

#[test]
fn the_games_of_another_speed_do_not_count() {
    let mut games = results(BEFORE, 15, 30, 1000);
    games.iter_mut().for_each(|game| game.speed = Speed::Blitz);
    games.extend(results(SINCE, 15, 30, 1000));
    let expected = Progressed::NothingBefore { games: 0, of: 30 };
    assert_eq!(answer(games), expected);
}

/// Won games from before the player began, so many of each kind: how many, the
/// Side, the moves and what the site calls the opening.
fn played(kinds: &[(usize, Side, &str, Option<&str>)]) -> Vec<FetchedGame> {
    let kinds = kinds
        .iter()
        .flat_map(|&(times, side, moves, opening)| {
            std::iter::repeat_n((side, moves, opening), times)
        })
        .collect::<Vec<_>>();
    let games = hourly(Speed::Rapid, kinds.len() as i64, BEFORE);
    games
        .into_iter()
        .zip(kinds)
        .map(|(game, (side, moves, opening))| FetchedGame {
            side,
            moves: moves.into(),
            opening: opening.map(Into::into),
            result: GameResult::Won,
            ..game
        })
        .collect()
}

const ITALIAN: (Side, &str) = (Side::White, "e4 e5 Nf3 Nc6 Bc4 Bc5");

#[test]
fn the_five_most_played_openings_and_the_rest() {
    let games = played(&[
        (1, Side::White, "e4 e5 d4 exd4", None),
        (2, Side::Black, "d4 f5 c4 Nf6", None),
        (3, Side::White, "c4 e5 Nc3 Nf6", None),
        (4, Side::Black, "e4 e6 d4 d5", None),
        (5, Side::Black, "e4 c6 d4 d5", None),
        (6, Side::White, "e4 e5 Nf3 Nc6 Bb5 a6", None),
        (7, ITALIAN.0, ITALIAN.1, None),
    ]);
    let charts = shown_of(&games).all;
    assert_eq!(charts.games, 28);
    let openings: Vec<_> = charts
        .openings
        .iter()
        .map(|opening| (opening.id.as_deref().unwrap(), opening.games))
        .collect();
    let expected = [
        ("italian-game", 7),
        ("ruy-lopez", 6),
        ("caro-kann-defense", 5),
        ("french-defense", 4),
        ("english-opening", 3),
    ];
    assert_eq!(openings, expected);
    let other = Results {
        won: 3,
        ..Results::default()
    };
    assert_eq!(charts.other, Some(other));
}

#[test]
fn the_same_opening_with_each_side_is_two() {
    let name = Some("Kadas Opening");
    let games = played(&[
        (2, Side::White, "h4 d5 h5 Nf6", name),
        (1, Side::Black, "h4 d5 h5 Nf6", name),
    ]);
    let charts = shown_of(&games).all;
    let openings: Vec<_> = charts
        .openings
        .iter()
        .map(|opening| (opening.name.as_str(), opening.side, opening.games))
        .collect();
    let expected = [
        ("Kadas Opening", Side::White, 2),
        ("Kadas Opening", Side::Black, 1),
    ];
    assert_eq!(openings, expected);
    assert_eq!(charts.other, None);
}

#[test]
fn the_score_takes_20_games() {
    let score = |count| {
        let games = played(&[(count, ITALIAN.0, ITALIAN.1, None)]);
        shown_of(&games).all.openings[0].score_percent
    };
    assert_eq!(score(19), None);
    assert_eq!(score(20), Some(100));
}

#[test]
fn fewer_than_20_games_since_the_player_began_show_all() {
    let games = |since| {
        let mut games = results(BEFORE, 0, 5, 1000);
        games.extend(results(SINCE, 0, since, 1000));
        let shown = shown_of(&games);
        (shown.since.map(|charts| charts.games), shown.all.games)
    };
    assert_eq!(games(19), (None, 24));
    assert_eq!(games(20), (Some(20), 25));
}

#[test]
fn losses_are_counted_by_how_they_ended() {
    let mut games = hourly(Speed::Rapid, 7, BEFORE);
    let ends = [
        (GameResult::Lost, Ending::Checkmate),
        (GameResult::Lost, Ending::Time),
        (GameResult::Lost, Ending::Time),
        (GameResult::Lost, Ending::Left),
        (GameResult::Won, Ending::Time),
        (GameResult::Won, Ending::Resignation),
        (GameResult::Drawn, Ending::Other),
    ];
    for (game, (result, ending)) in games.iter_mut().zip(ends) {
        (game.result, game.ending) = (result, ending);
    }
    let loss = |ending, games| Loss { ending, games };
    let expected = [
        loss(Ending::Time, 2),
        loss(Ending::Checkmate, 1),
        loss(Ending::Left, 1),
    ];
    assert_eq!(shown_of(&games).all.losses, expected);
}
