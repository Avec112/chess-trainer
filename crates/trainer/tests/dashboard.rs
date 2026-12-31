//! What the dashboard shows of the player's games.

mod common;

use std::path::PathBuf;

use common::{Calendar, back_to_0_6_0, check, environment, fetched_game, learn, play_from_memory};
use jiff::{SignedDuration, Timestamp, tz::TimeZone};
use trainer::{
    Account, Change, Content, Ending, Environment, ExerciseFile, FetchedGame, GameCharts,
    GameResult, Level, Loss, Motif, PlannedDay, Played, PlayedDay, Progressed, RatingChange,
    RatingPoint, Results, Share, ShownGames, Side, Site, Speed, Split, Trained, TrainedDay,
    TrainedIn, TrainedStanding, Trainer,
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

    fn open_in_oslo(&self) -> Trainer {
        let clock = self.calendar.environment(&self.database).clock;
        let oslo = TimeZone::get("Europe/Oslo").unwrap();
        Trainer::open(Environment {
            clock: Box::new(move || clock().with_time_zone(oslo.clone())),
            ..environment(&self.database)
        })
        .unwrap()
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

fn point(at: &str, rating: u32) -> RatingPoint {
    RatingPoint {
        result: GameResult::Drawn,
        at: at.into(),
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
    assert_eq!(shown.ratings[0], point("2026-01-20T10:00", 900));
}

#[test]
fn every_game_has_its_rating_and_local_time() {
    let setup = Setup::new();
    let mut trainer = setup.open_in_oslo();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    let at_once = |address: &str, rating| FetchedGame {
        address: address.into(),
        ..rated("2026-01-12T10:00:00Z", rating)
    };
    let games = vec![
        rated("2026-01-09T10:00:00Z", 800),
        // 23:30 and 00:30 in Oslo.
        FetchedGame {
            result: GameResult::Lost,
            ..rated("2026-01-09T22:30:00Z", 810)
        },
        rated("2026-01-09T23:30:00Z", 820),
        at_once("b", 830),
        at_once("a", 840),
    ];
    check(&mut trainer, &zoe, games);
    let shown = shown_games(&trainer);
    let expected = [
        point("2026-01-09T11:00", 800),
        RatingPoint {
            result: GameResult::Lost,
            ..point("2026-01-09T23:30", 810)
        },
        point("2026-01-10T00:30", 820),
        point("2026-01-12T11:00", 830),
        point("2026-01-12T11:00", 840),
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
fn a_draw_counts_as_half_a_win() {
    let mut games = results(BEFORE, 0, 100, 1000);
    games
        .iter_mut()
        .for_each(|game| game.result = GameResult::Drawn);
    games.extend(results(SINCE, 50, 100, 1000));
    let expected = Progressed::Compared {
        change: Change::NoClearChange,
        before: 100,
        since: 100,
    };
    assert_eq!(answer(games), expected);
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

/// The games of all Accounts are sorted together.
#[test]
fn the_charts_have_the_games_of_the_shown_account_and_speed() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    let ruy_lopez = (Side::White, "e4 e5 Nf3 Nc6 Bb5 a6");
    let caro_kann = (Side::Black, "e4 c6 d4 d5");
    let french = (Side::Black, "e4 e6 d4 d5");
    let unreadable = (1, Side::White, "e4 nonsense", None);
    for (account, rapid, blitz) in [(&zoe, ITALIAN, ruy_lopez), (&adam, caro_kann, french)] {
        trainer.add_account(account).unwrap();
        let mut games = played(&[
            (1, rapid.0, rapid.1, None),
            unreadable,
            (3, blitz.0, blitz.1, None),
            (1, rapid.0, rapid.1, None),
            unreadable,
        ]);
        for game in &mut games[2..5] {
            game.speed = Speed::Blitz;
        }
        check(&mut trainer, account, games);
    }
    for (account, speed, id, games) in [
        (&zoe, Speed::Rapid, "italian-game", 2),
        (&zoe, Speed::Blitz, "ruy-lopez", 3),
        (&adam, Speed::Rapid, "caro-kann-defense", 2),
        (&adam, Speed::Blitz, "french-defense", 3),
    ] {
        trainer.set_shown(account, Some(speed)).unwrap();
        let all = shown_games(&trainer).all;
        assert_eq!(all.games, games as usize);
        let openings: Vec<_> = all
            .openings
            .iter()
            .map(|opening| (opening.id.as_deref(), opening.games))
            .collect();
        assert_eq!(openings, [(Some(id), games)]);
    }
}

/// The day after a Line is learned in `trained_in_italian`.
const AFTER: &str = "2026-01-31T00:00:00Z";

/// So many games in the Italian Game from `first`, with `moves` in all but
/// `stayed` of them.
fn italian(first: &str, stayed: usize, games: usize, moves: &str) -> Vec<FetchedGame> {
    let mut italian = hourly(Speed::Rapid, games as i64, first);
    for (number, game) in italian.iter_mut().enumerate() {
        game.side = ITALIAN.0;
        game.moves = if number < stayed { ITALIAN.1 } else { moves }.into();
    }
    italian
}

const LEFT_BY_PLAYER: &str = "e4 e5 Nf3 Nc6 Bc4 Bc5 h4 h5";
const LEFT_BY_OPPONENT: &str = "e4 e5 Nf3 Nc6 Bc4 a5 h4 h5";

/// Where the player stands in the Italian Game with these games, when the first
/// Line was learned on 2026-01-30 and another later.
fn trained_in_italian(games: Vec<FetchedGame>) -> TrainedStanding {
    let setup = Setup::new();
    let mut trainer = setup.open();
    learn(&mut trainer, "italian-giuoco-pianissimo");
    setup.calendar.advance(5);
    learn(&mut trainer, "italian-polerio");
    setup.calendar.advance(5);
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    check(&mut trainer, &zoe, games);
    let trained = trainer.dashboard().unwrap().trained;
    let [Trained { what, standing }] = &trained[..] else {
        panic!("not one row: {trained:?}");
    };
    let italian = TrainedIn::Opening {
        id: "italian-game".into(),
        name: "Italian Game".into(),
        side: Side::White,
    };
    assert_eq!(*what, italian);
    standing.clone()
}

fn share(right: u32, of: u32) -> Share {
    Share { right, of }
}

fn compared(before: Share, now: Share, change: Change) -> TrainedStanding {
    TrainedStanding::Compared {
        before,
        now,
        change,
    }
}

#[test]
fn staying_in_the_lines_is_compared_with_before_they_were_learned() {
    for (before, now, change) in [
        (3, 7, Change::Better),
        (3, 6, Change::NoClearChange),
        (6, 3, Change::NoClearChange),
        (7, 3, Change::Lower),
    ] {
        let mut games = italian(BEFORE, before, 10, LEFT_BY_PLAYER);
        games.extend(italian(AFTER, now, 10, LEFT_BY_PLAYER));
        let expected = compared(share(before as u32, 10), share(now as u32, 10), change);
        assert_eq!(trained_in_italian(games), expected);
    }
}

#[test]
fn the_opponent_leaving_first_is_not_held_against_the_player() {
    let mut games = italian(BEFORE, 0, 10, LEFT_BY_PLAYER);
    games.extend(italian(AFTER, 0, 10, LEFT_BY_OPPONENT));
    let expected = compared(share(0, 10), share(10, 10), Change::Better);
    assert_eq!(trained_in_italian(games), expected);
}

#[test]
fn games_of_every_account_and_speed_count_for_an_opening() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    learn(&mut trainer, "italian-giuoco-pianissimo");
    setup.calendar.advance(5);
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    let mut games = italian(BEFORE, 1, 10, LEFT_BY_PLAYER);
    games.extend(italian(AFTER, 4, 5, LEFT_BY_PLAYER));
    check(&mut trainer, &zoe, games);
    let mut blitz = italian(AFTER, 5, 5, LEFT_BY_PLAYER);
    blitz.iter_mut().for_each(|game| game.speed = Speed::Blitz);
    check(&mut trainer, &adam, blitz);

    trainer.set_shown(&zoe, Some(Speed::Rapid)).unwrap();
    let trained = trainer.dashboard().unwrap().trained;
    let expected = compared(share(1, 10), share(9, 10), Change::Better);
    assert_eq!(trained[0].standing, expected);
    trainer.set_shown(&adam, Some(Speed::Blitz)).unwrap();
    assert_eq!(trainer.dashboard().unwrap().trained, trained);
}

#[test]
fn the_day_the_line_was_learned_counts_on_neither_side() {
    let mut games = italian("2026-01-29T14:00:00Z", 10, 10, LEFT_BY_PLAYER);
    games.extend(italian("2026-01-30T00:00:00Z", 0, 24, LEFT_BY_PLAYER));
    games.extend(italian(AFTER, 10, 10, LEFT_BY_PLAYER));
    let expected = compared(share(10, 10), share(10, 10), Change::NoClearChange);
    assert_eq!(trained_in_italian(games), expected);
}

#[test]
fn an_opening_needs_10_games_on_each_side() {
    let sides = |before, now| {
        let mut games = italian(BEFORE, 0, before, LEFT_BY_PLAYER);
        games.extend(italian(AFTER, 8, now, LEFT_BY_PLAYER));
        trained_in_italian(games)
    };
    let waiting = TrainedStanding::Waiting { have: 9, need: 10 };
    assert_eq!(sides(10, 9), waiting);
    assert_eq!(sides(9, 9), waiting);
    let only_now = TrainedStanding::OnlyNow { now: share(8, 10) };
    assert_eq!(sides(9, 10), only_now);
}

const MATE: &str = "2kr1b1r/p1p2pp1/2pqb3/7p/3N2n1/2NPB3/PPP2PPP/R2Q1RK1 w - - 2 13,d4e6 d6h2";

/// Where the player stands with mate in one after these tries, as the number of
/// the Exercise and whether it was right. The Beginner Exercises are 0 to 59, and
/// the Improving ones 60 to 119.
fn trained_in_mate(tries: &[(usize, bool)]) -> Vec<TrainedStanding> {
    let setup = Setup::new();
    let rows = |ids: std::ops::Range<usize>| {
        let rows: Vec<_> = ids.map(|id| format!("{id},{MATE}")).collect();
        rows.join("\n")
    };
    let (beginner, improving) = (rows(0..60), rows(60..120));
    let file = |level, rows| ExerciseFile {
        motif: Motif::MateInOne,
        level,
        rows,
    };
    let content = Content {
        exercises: &[
            file(Level::Beginner, &beginner),
            file(Level::Improving, &improving),
        ],
        ..Content::default()
    };
    let environment = setup.calendar.environment(&setup.database);
    let trainer = Trainer::with_content(environment, content).unwrap();
    for (id, is_right) in tries {
        add_try(&setup, "mate-in-one", &id.to_string(), 0, *is_right, 1000);
    }
    let trained = trainer.dashboard().unwrap().trained;
    let standing = |it: Trained| {
        let mate = Motif::MateInOne;
        assert_eq!(it.what, TrainedIn::Motif { motif: mate });
        it.standing
    };
    trained.into_iter().map(standing).collect()
}

/// A first try at an Exercise so many days before 2026-01-30.
fn add_try(setup: &Setup, motif: &str, id: &str, days_ago: u32, is_right: bool, millis: u32) {
    let connection = rusqlite::Connection::open(&setup.database).unwrap();
    connection
        .execute(
            "INSERT INTO exercise_try (exercise_id, motif, tried_on, is_right, millis)
             VALUES (?1, ?2, date('2026-01-30', ?3), ?4, ?5)",
            (id, motif, format!("-{days_ago} days"), is_right, millis),
        )
        .unwrap();
}

/// Tries at so many different Exercises, the first `right` of them right.
fn tries(first: usize, right: usize, count: usize) -> Vec<(usize, bool)> {
    (0..count).map(|it| (first + it, it < right)).collect()
}

#[test]
fn a_motif_compares_the_first_20_exercises_with_the_latest_20() {
    for (now, change) in [(16, Change::Better), (15, Change::NoClearChange)] {
        let mut all = tries(0, 11, 20);
        // Those between count on neither side.
        all.extend(tries(20, 0, 10));
        all.extend(tries(30, now, 20));
        let expected = compared(share(11, 20), share(now as u32, 20), change);
        assert_eq!(trained_in_mate(&all), [expected]);
    }
    let waiting = TrainedStanding::Waiting { have: 39, need: 40 };
    assert_eq!(trained_in_mate(&tries(0, 39, 39)), [waiting]);
}

#[test]
fn an_exercise_that_returns_counts_only_the_first_time() {
    let mut all = tries(0, 0, 20);
    all.extend(tries(0, 20, 20));
    let waiting = TrainedStanding::Waiting { have: 20, need: 40 };
    assert_eq!(trained_in_mate(&all), [waiting]);
    all.extend(tries(20, 0, 20));
    all.extend(tries(20, 20, 20));
    let expected = compared(share(0, 20), share(0, 20), Change::NoClearChange);
    assert_eq!(trained_in_mate(&all), [expected]);
}

#[test]
fn exercises_of_another_level_do_not_count() {
    let mut all = tries(60, 40, 40);
    assert_eq!(trained_in_mate(&all), []);
    all.extend(tries(0, 1, 1));
    let waiting = TrainedStanding::Waiting { have: 1, need: 40 };
    assert_eq!(trained_in_mate(&all), [waiting]);
}

#[test]
fn all_right_both_times_is_no_change() {
    let expected = compared(share(20, 20), share(20, 20), Change::NoClearChange);
    assert_eq!(trained_in_mate(&tries(0, 40, 40)), [expected]);

    let mut all = tries(0, 0, 20);
    all.extend(tries(20, 20, 20));
    let expected = compared(share(0, 20), share(20, 20), Change::Better);
    assert_eq!(trained_in_mate(&all), [expected]);
}

/// Beginner Exercises that ship in the app.
const MATE_IN_ONE: &str = "000rZ";
const MATE_IN_TWO: &str = "00Cfq";
const FORK: &str = "00BNd";

#[test]
fn what_was_trained_most_lately_comes_first() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let order = |trainer: &Trainer| -> Vec<String> {
        let trained = trainer.dashboard().unwrap().trained;
        let name = |it: Trained| match it.what {
            TrainedIn::Opening { id, .. } => id,
            TrainedIn::Motif { motif } => motif.name().into(),
        };
        trained.into_iter().map(name).collect()
    };
    let minutes = |count: u32| count * 60_000;
    // Without any time they keep their order, whichever was learned first.
    learn(&mut trainer, "caro-kann-advance");
    learn(&mut trainer, "italian-giuoco-pianissimo");
    add_try(&setup, "fork", FORK, 0, true, 0);
    add_try(&setup, "mate-in-two", MATE_IN_TWO, 0, true, 0);
    add_try(&setup, "your-games", "1", 0, true, minutes(1));
    let (italian, caro_kann) = ("italian-game", "caro-kann-defense");
    let expected = [italian, caro_kann, "mate-in-two", "fork"];
    assert_eq!(order(&trainer), expected);

    // The 30 days have today in them.
    add_try(&setup, "mate-in-two", MATE_IN_TWO, 30, true, minutes(1));
    add_try(&setup, "mate-in-two", MATE_IN_TWO, 31, true, minutes(1));
    add_try(&setup, "fork", FORK, 29, true, 1);
    let expected = ["fork", italian, caro_kann, "mate-in-two"];
    assert_eq!(order(&trainer), expected);

    // Lines and Snapshots both count for an Opening.
    let connection = rusqlite::Connection::open(&setup.database).unwrap();
    connection
        .execute_batch(
            "INSERT INTO line_try (line_id, completed_on, mode, is_retry, wrong_moves, millis)
             VALUES ('caro-kann-exchange', '2026-01-30', 'practice', 0, 0, 100000);
             INSERT INTO snapshot_try (opening_id, position, tried_on, is_right, millis)
             VALUES ('caro-kann-defense', '', '2026-01-30', 1, 50000),
                    ('italian-game', '', '2026-01-30', 1, 32400000)",
        )
        .unwrap();
    // The Snapshot was left open for nine hours, and counts two minutes.
    let expected = [caro_kann, italian, "fork", "mate-in-two"];
    assert_eq!(order(&trainer), expected);

    // So were these. Two minutes count for each move the player finds.
    add_try(&setup, "mate-in-one", MATE_IN_ONE, 0, true, minutes(540));
    add_try(&setup, "mate-in-two", MATE_IN_TWO, 0, true, minutes(540));
    let expected = ["mate-in-two", caro_kann, italian, "mate-in-one", "fork"];
    assert_eq!(order(&trainer), expected);
}

fn trained_day(day: &str, lines: u32, snapshots: u32, exercises: u32) -> TrainedDay {
    TrainedDay {
        day: day.into(),
        lines,
        snapshots,
        exercises,
    }
}

/// The days with games, and how many each has.
fn played_days(played: &Played) -> Vec<(&str, u32)> {
    let days = played.days.iter();
    days.map(|PlayedDay { day, games }| (day.as_str(), *games))
        .collect()
}

/// A try at a Snapshot on 2026-01-30.
fn add_snapshot_try(setup: &Setup, millis: u32) {
    let connection = rusqlite::Connection::open(&setup.database).unwrap();
    connection
        .execute(
            "INSERT INTO snapshot_try (opening_id, position, tried_on, is_right, millis)
             VALUES ('italian-game', '', '2026-01-30', 1, ?1)",
            [millis],
        )
        .unwrap();
}

#[test]
fn a_trained_day_counts_lines_snapshots_and_exercises() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    assert_eq!(trainer.dashboard().unwrap().trained_days, []);
    learn(&mut trainer, "italian-giuoco-pianissimo");
    learn(&mut trainer, "italian-polerio");
    add_snapshot_try(&setup, 0);
    add_try(&setup, "fork", FORK, 0, false, 0);
    add_try(&setup, "your-games", "1", 0, true, 0);
    add_try(&setup, "your-games", "2", 0, true, 0);
    add_try(&setup, "fork", FORK, 200, true, 0);
    setup.calendar.advance(2);
    let view = trainer.start_practice("italian-polerio").unwrap();
    play_from_memory(&mut trainer, view);
    let expected = [
        trained_day("2025-07-14", 0, 0, 1),
        trained_day("2026-01-30", 2, 1, 3),
        trained_day("2026-02-01", 1, 0, 0),
    ];
    assert_eq!(trainer.dashboard().unwrap().trained_days, expected);
}

#[test]
fn a_line_learned_before_the_log_has_its_day() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    learn(&mut trainer, "italian-giuoco-pianissimo");
    let connection = rusqlite::Connection::open(&setup.database).unwrap();
    connection.execute("DELETE FROM line_try", ()).unwrap();
    setup.calendar.advance(1);
    learn(&mut trainer, "italian-polerio");
    let mut expected = vec![
        trained_day("2026-01-30", 1, 0, 0),
        trained_day("2026-01-31", 1, 0, 0),
    ];
    assert_eq!(trainer.dashboard().unwrap().trained_days, expected);

    // Learned again, it keeps the first day too.
    setup.calendar.advance(1);
    learn(&mut trainer, "italian-giuoco-pianissimo");
    expected.push(trained_day("2026-02-01", 1, 0, 0));
    assert_eq!(trainer.dashboard().unwrap().trained_days, expected);
}

#[test]
fn played_days_are_of_every_account_also_before_the_player_began() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    assert_eq!(trainer.dashboard().unwrap().played, None);
    let (zoe, adam) = (lichess("zoe"), lichess("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    check(&mut trainer, &zoe, vec![]);
    assert_eq!(trainer.dashboard().unwrap().played, None);

    setup.calendar.advance(1);
    let mut games = hourly(Speed::Rapid, 2, "2026-01-10T10:00:00Z");
    // Played, also if it cannot be read.
    games[0].moves = "e4 nonsense".into();
    games.extend(hourly(Speed::Blitz, 1, "2026-01-31T10:00:00Z"));
    check(&mut trainer, &zoe, games);
    let blitz = hourly(Speed::Blitz, 1, "2026-01-10T10:00:00Z");
    check(&mut trainer, &adam, blitz);
    let played = trainer.dashboard().unwrap().played.unwrap();
    let expected = [("2026-01-10", 3), ("2026-01-31", 1)];
    assert_eq!(played_days(&played), expected);
}

#[test]
fn days_before_the_games_were_fetched_are_not_known() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam, bob) = (lichess("zoe"), lichess("adam"), lichess("bob"));
    for account in [&zoe, &adam, &bob] {
        trainer.add_account(account).unwrap();
    }
    let game = || hourly(Speed::Rapid, 1, "2026-01-20T10:00:00Z");
    let known = |trainer: &Trainer| {
        let played = trainer.dashboard().unwrap().played.unwrap();
        (played.from, played.to)
    };
    let days = |from: &str, to: &str| (from.to_owned(), to.to_owned());
    // The first check goes a year back.
    check(&mut trainer, &zoe, game());
    assert_eq!(known(&trainer), days("2025-01-30", "2026-01-30"));
    setup.calendar.advance(5);
    check(&mut trainer, &adam, game());
    setup.calendar.advance(5);
    // An Account without games says nothing.
    check(&mut trainer, &bob, vec![]);
    // Only zoe is kept up to date, as the first Account is.
    assert_eq!(known(&trainer), days("2025-02-04", "2026-01-30"));
    check(&mut trainer, &zoe, vec![]);
    assert_eq!(known(&trainer), days("2025-02-04", "2026-02-09"));
}

#[test]
fn days_are_known_up_to_the_check_that_waited_longest() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let (zoe, adam, bob) = (lichess("zoe"), lichess("adam"), lichess("bob"));
    for account in [&zoe, &adam, &bob] {
        trainer.add_account(account).unwrap();
    }
    let game = || hourly(Speed::Rapid, 1, "2026-01-20T10:00:00Z");
    let to = |trainer: &Trainer| trainer.dashboard().unwrap().played.unwrap().to;
    check(&mut trainer, &bob, game());
    setup.calendar.advance(2);
    check(&mut trainer, &zoe, game());
    setup.calendar.advance(3);
    check(&mut trainer, &adam, game());
    trainer.set_kept_up_to_date(&adam, true).unwrap();
    // zoe and adam are kept up to date. bob, checked before them, is not.
    assert_eq!(to(&trainer), "2026-02-01");
    for account in [&zoe, &adam] {
        trainer.set_kept_up_to_date(account, false).unwrap();
    }
    assert_eq!(to(&trainer), "2026-02-04");
}

#[test]
fn a_day_ends_at_midnight_where_the_player_is() {
    let setup = Setup::new();
    let mut trainer = setup.open_in_oslo();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    // 23:30 and 00:30 in Oslo.
    let games = hourly(Speed::Rapid, 2, "2026-01-09T22:30:00Z");
    check(&mut trainer, &zoe, games);
    let played = trainer.dashboard().unwrap().played.unwrap();
    let expected = [("2026-01-09", 1), ("2026-01-10", 1)];
    assert_eq!(played_days(&played), expected);
}

#[test]
fn the_split_is_of_the_last_30_days() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    // The clock stands still, so the Line took no time.
    learn(&mut trainer, "italian-polerio");
    add_try(&setup, "fork", FORK, 30, true, 1000);
    assert_eq!(trainer.dashboard().unwrap().split, None);

    let connection = rusqlite::Connection::open(&setup.database).unwrap();
    connection
        .execute("UPDATE line_try SET millis = 300000", ())
        .unwrap();
    add_snapshot_try(&setup, 1);
    add_try(&setup, "fork", FORK, 29, true, 20);
    add_try(&setup, "mate-in-one", MATE_IN_ONE, 0, false, 3);
    add_try(&setup, "your-games", "1", 0, true, 4000);
    let expected = Split {
        openings: 300_001,
        exercises: 23,
        your_games: 4000,
    };
    assert_eq!(trainer.dashboard().unwrap().split, Some(expected));
}

#[test]
fn an_exercise_left_open_does_not_become_hours() {
    let minutes = |count: u32| count * 60_000;
    for (motif, id, counted) in [
        ("mate-in-one", MATE_IN_ONE, minutes(2)),
        ("mate-in-two", MATE_IN_TWO, minutes(4)),
    ] {
        let setup = Setup::new();
        let trainer = setup.open();
        add_try(&setup, motif, id, 0, true, minutes(540));
        let split = trainer.dashboard().unwrap().split.unwrap();
        assert_eq!(split.exercises, u64::from(counted), "{motif}");
    }
}

#[test]
fn reset_progress_starts_the_page_again() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    learn(&mut trainer, "italian-polerio");
    add_snapshot_try(&setup, 1000);
    add_try(&setup, "fork", FORK, 0, true, 1000);
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    let games = hourly(Speed::Rapid, 2, "2026-01-20T10:00:00Z");
    check(&mut trainer, &zoe, games);
    setup.calendar.advance(5);
    let before = trainer.dashboard().unwrap();
    assert_eq!(before.trained.len(), 2);
    trainer.reset_progress().unwrap();

    let after = trainer.dashboard().unwrap();
    assert_eq!(after.began_on, "2026-02-04");
    assert_eq!(after.trained_days, []);
    assert_eq!(after.trained, []);
    assert_eq!(after.split, None);
    assert!(after.played.is_some());
    assert_eq!(after.played, before.played);
}

fn planned(weekday: u8, time: Option<&str>) -> PlannedDay {
    PlannedDay {
        weekday,
        time: time.map(String::from),
    }
}

fn plan_of(trainer: &Trainer) -> Vec<PlannedDay> {
    trainer.dashboard().unwrap().planned_days
}

#[test]
fn there_is_no_plan_until_the_player_makes_one() {
    let setup = Setup::new();
    assert_eq!(plan_of(&setup.open()), []);
}

#[test]
fn the_plan_is_remembered_from_monday() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let monday = planned(1, Some("18:30"));
    let (wednesday, saturday) = (planned(3, None), planned(6, None));
    let days = [saturday.clone(), monday.clone(), wednesday.clone()];
    trainer.set_planned_days(&days).unwrap();
    drop(trainer);

    assert_eq!(plan_of(&setup.open()), [monday, wednesday, saturday]);
}

#[test]
fn a_new_plan_replaces_the_old() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let old = [planned(1, None), planned(2, None)];
    trainer.set_planned_days(&old).unwrap();
    let new = [planned(2, Some("08:00")), planned(7, None)];
    trainer.set_planned_days(&new).unwrap();
    assert_eq!(plan_of(&trainer), new);
    trainer.set_planned_days(&[]).unwrap();
    assert_eq!(plan_of(&trainer), []);
}

#[test]
fn a_plan_that_cannot_be_right_changes_nothing() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let old = [planned(1, Some("18:30"))];
    trainer.set_planned_days(&old).unwrap();
    let wrong = [
        planned(0, None),
        planned(8, None),
        planned(2, None),
        planned(3, Some("24:00")),
        planned(3, Some("29:00")),
        planned(3, Some("8:00")),
        planned(3, Some("")),
    ];
    for day in wrong {
        // After a good day, which must not be saved either. Tuesday is twice.
        let days = [planned(2, None), day.clone()];
        assert!(trainer.set_planned_days(&days).is_err(), "{day:?}");
        assert_eq!(plan_of(&trainer), old, "{day:?}");
    }
}

#[test]
fn reset_progress_keeps_the_plan() {
    let setup = Setup::new();
    let mut trainer = setup.open();
    let days = [planned(4, Some("07:30"))];
    trainer.set_planned_days(&days).unwrap();
    trainer.reset_progress().unwrap();
    assert_eq!(plan_of(&trainer), days);
}

#[test]
fn a_database_from_0_6_0_gets_no_plan() {
    let setup = Setup::new();
    drop(setup.open());
    back_to_0_6_0(&rusqlite::Connection::open(&setup.database).unwrap());

    let mut trainer = setup.open();
    assert_eq!(plan_of(&trainer), []);
    let days = [planned(5, None)];
    trainer.set_planned_days(&days).unwrap();
    assert_eq!(plan_of(&trainer), days);
}
