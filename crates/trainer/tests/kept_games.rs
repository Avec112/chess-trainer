//! The player's games, kept on the computer.

mod common;

use std::{
    collections::BTreeMap,
    path::PathBuf,
    sync::{LazyLock, Mutex},
};

use common::{Calendar, back_to_0_6_0, environment, fetched_game};
use jiff::{SignedDuration, Timestamp, Zoned};
use trainer::{
    Account, Answer, Ask, Ending, Environment, FetchKind, FetchedGame, Fetching, GameResult,
    LichessAsk, Selection, Side, Site, Speed, Trainer, TurningPoint,
};

fn chess_com(username: &str) -> Account {
    Account::new(Site::ChessCom, username).unwrap()
}

/// Every game of the Account.
fn everything(account: &Account) -> Selection {
    Selection {
        accounts: vec![account.clone()],
        speeds: Speed::ALL.to_vec(),
        from_month: None,
        to_month: None,
    }
}

#[test]
fn a_kept_game_is_read_back_with_all_its_parts() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    let adam = chess_com("adam");
    trainer.add_account(&adam).unwrap();
    let all = FetchedGame {
        address: "https://www.chess.com/game/live/2".into(),
        ended_at: "2026-01-09T10:00:00Z".parse().unwrap(),
        speed: Speed::Rapid,
        side: Side::White,
        result: GameResult::Lost,
        ending: Ending::Time,
        rating: Some(938),
        opponent_rating: Some(921),
        opening: Some("Italian Game".into()),
        moves: "e4 e5 Nf3".into(),
    };
    let few = FetchedGame {
        address: "https://www.chess.com/game/live/1".into(),
        ended_at: "2026-01-08T10:00:00Z".parse().unwrap(),
        ending: Ending::Other,
        rating: None,
        opponent_rating: None,
        opening: None,
        ..all.clone()
    };
    let games = [all, few];
    trainer.keep_month(&adam, "2026-01", &games).unwrap();
    drop(trainer);

    let trainer = calendar.open(&database);
    let kept = trainer.kept_to_go_through(&adam, &everything(&adam));
    assert_eq!(kept.unwrap(), games);
}

#[test]
fn a_game_can_end_in_every_way() {
    let mut trainer = common::trainer();
    let adam = chess_com("adam");
    trainer.add_account(&adam).unwrap();
    let endings = [
        Ending::Checkmate,
        Ending::Resignation,
        Ending::Time,
        Ending::Left,
        Ending::Other,
    ];
    let games = endings
        .iter()
        .enumerate()
        .map(|(day, &ending)| FetchedGame {
            ending,
            ..fetched_game(Speed::Blitz, &format!("2025-12-{:02}T10:00:00Z", 20 - day))
        });
    let games: Vec<_> = games.collect();
    trainer.keep_month(&adam, "2025-12", &games).unwrap();
    let kept = trainer.kept_to_go_through(&adam, &everything(&adam));
    assert_eq!(kept.unwrap(), games);
}

#[test]
fn two_games_that_ended_in_the_same_instant_are_both_kept() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Calendar::starting_in_january().open(&database);
    let adam = chess_com("adam");
    trainer.add_account(&adam).unwrap();
    let twice = [
        fetched_game(Speed::Blitz, "2026-01-09T10:00:00Z"),
        fetched_game(Speed::Rapid, "2026-01-09T10:00:00Z"),
    ];
    trainer.keep_month(&adam, "2026-01", &twice).unwrap();
    let kept: u32 = rusqlite::Connection::open(&database)
        .unwrap()
        .query_row("SELECT count(*) FROM kept_game", (), |row| row.get(0))
        .unwrap();
    assert_eq!(kept, 2);

    // Only the end tells a game that is gone through from another.
    let in_run = trainer.kept_to_go_through(&adam, &everything(&adam));
    assert_eq!(in_run.unwrap(), twice[..1]);
    for game in &twice {
        trainer
            .save_gone_through(&adam, game.ended_at, game.speed, &[])
            .unwrap();
    }
    assert_eq!(trainer.turning_points().unwrap().games, 1);
}

#[test]
fn an_upgrade_keeps_what_is_gone_through_and_forgets_the_months() {
    let folder = tempfile::tempdir().unwrap();
    let database = folder.path().join("progress.sqlite");
    let calendar = Calendar::starting_in_january();
    let mut trainer = calendar.open(&database);
    let adam = chess_com("adam");
    trainer.add_account(&adam).unwrap();
    let ended_at = "2025-11-09T10:00:00Z".parse().unwrap();
    let point = TurningPoint {
        move_number: 3,
        start: "r1bqkbnr/pppp1ppp/2n5/4p3/2B1P3/8/PPPP1PPP/RNBQK1NR w KQkq - 2 3".into(),
        opponent_move: Some("d1h5".into()),
        played: "g8f6".into(),
        best_line: vec!["g7g6".into()],
        answer_line: vec!["h5f7".into()],
        chance_before: 47,
        chance_after: 0,
        score_before: None,
        score_after: None,
        missed: false,
        gain: None,
        exercise: None,
    };
    trainer
        .save_gone_through(&adam, ended_at, Speed::Blitz, &[point])
        .unwrap();
    trainer
        .set_level(trainer::Level::Improving)
        .expect("one who is shown every Turning Point");
    drop(trainer);
    let connection = rusqlite::Connection::open(&database).unwrap();
    back_to_0_6_0(&connection);
    connection
        .execute_batch(
            "INSERT INTO kept_month SELECT id, '2025-11' FROM account;
             INSERT INTO kept_game
             SELECT id, '2025-11', 0, 'blitz', 1, 'won', 'e4' FROM account;",
        )
        .unwrap();
    drop(connection);

    let trainer = calendar.open(&database);
    let screen = trainer.turning_points().unwrap();
    assert_eq!((screen.games, screen.turning_points.len()), (1, 1));
    let chosen = everything(&adam);
    let listed = ["2025-11".to_owned()];
    let next = trainer.next_month(&adam, &chosen, &listed, &[]).unwrap();
    assert_eq!(next.as_deref(), Some("2025-11"));
    assert_eq!(trainer.kept_to_go_through(&adam, &chosen).unwrap(), []);
}

fn lichess(username: &str) -> Account {
    Account::new(Site::Lichess, username).unwrap()
}

fn time(text: &str) -> Timestamp {
    text.parse().unwrap()
}

/// Noon on 30 January 2026, when `Player` begins.
const NOW: &str = "2026-01-30T12:00:00Z";

/// One Account, and a database the test can look into.
struct Player {
    _folder: tempfile::TempDir,
    database: PathBuf,
    calendar: Calendar,
    trainer: Trainer,
    account: Account,
}

impl Player {
    fn new(account: Account) -> Self {
        let folder = tempfile::tempdir().unwrap();
        let database = folder.path().join("progress.sqlite");
        let calendar = Calendar::starting_in_january();
        let mut trainer = calendar.open(&database);
        trainer.add_account(&account).unwrap();
        Self {
            _folder: folder,
            database,
            calendar,
            trainer,
            account,
        }
    }

    fn start(&mut self, kind: FetchKind) -> Fetching {
        self.trainer
            .start_game_fetch(&self.account, kind)
            .unwrap()
            .expect("it is not too early")
    }

    /// Answers one fetch to its end, or `most` times, and returns what was asked.
    fn answer(&mut self, kind: FetchKind, most: usize, site: impl Fn(&Ask) -> Answer) -> Vec<Ask> {
        let mut fetching = self.start(kind);
        let mut asked = vec![];
        while asked.len() < most
            && let Some(ask) = fetching.next().cloned()
        {
            self.trainer.take_answer(&mut fetching, site(&ask)).unwrap();
            asked.push(ask);
        }
        asked
    }

    fn fetch(&mut self, kind: FetchKind, site: impl Fn(&Ask) -> Answer) -> Vec<Ask> {
        self.answer(kind, usize::MAX, site)
    }

    fn games(&self) -> u32 {
        let connection = rusqlite::Connection::open(&self.database).unwrap();
        connection
            .query_row("SELECT count(*) FROM kept_game", (), |row| row.get(0))
            .unwrap()
    }

    /// A time stored about the Account.
    fn stored(&self, column: &str) -> Option<Timestamp> {
        let connection = rusqlite::Connection::open(&self.database).unwrap();
        let query = format!("SELECT {column} FROM account");
        let millis: Option<i64> = connection.query_row(&query, (), |row| row.get(0)).unwrap();
        millis.map(|millis| Timestamp::from_millisecond(millis).unwrap())
    }

    fn set(&self, column: &str, at: &str) {
        let connection = rusqlite::Connection::open(&self.database).unwrap();
        connection
            .execute(
                &format!("UPDATE account SET {column} = ?1"),
                [time(at).as_millisecond()],
            )
            .unwrap();
    }
}

/// As Lichess answers about games of one minute that started then, all blitz.
/// The Account was made in March 2021.
fn lichess_with(starts: Vec<Timestamp>) -> impl Fn(&Ask) -> Answer {
    lichess_with_speeds(
        starts
            .into_iter()
            .map(|start| (start, Speed::Blitz))
            .collect(),
    )
}

fn lichess_with_speeds(games: Vec<(Timestamp, Speed)>) -> impl Fn(&Ask) -> Answer {
    move |ask| {
        let ask = match ask {
            Ask::Joined => return Answer::Joined(Some(time("2021-03-15T12:00:00Z"))),
            Ask::Lichess(ask) => ask,
            other => panic!("not for Lichess: {other:?}"),
        };
        let mut found: Vec<_> = games
            .iter()
            .filter(|(start, speed)| {
                ask.speeds.contains(speed)
                    && ask.since.is_none_or(|since| since <= *start)
                    && ask.until.is_none_or(|until| *start <= until)
            })
            .collect();
        found.sort_by_key(|(start, _)| std::cmp::Reverse(*start));
        found.truncate(ask.most_games);
        Answer::Lichess {
            lines: found.len(),
            oldest_start: found.last().map(|(start, _)| *start),
            games: found
                .iter()
                .map(|(start, speed)| {
                    let ended_at = *start + SignedDuration::from_mins(1);
                    fetched_game(*speed, &ended_at.to_string())
                })
                .collect(),
        }
    }
}

/// So many starts, an hour apart, the last at `newest`.
fn hourly(count: i64, newest: &str) -> Vec<Timestamp> {
    let newest = time(newest);
    let start = |hour| newest - SignedDuration::from_hours(hour);
    (0..count).map(start).collect()
}

fn page(ask: &Ask) -> &LichessAsk {
    match ask {
        Ask::Lichess(ask) => ask,
        other => panic!("not for games: {other:?}"),
    }
}

const JANUARY_29: &str = "2026-01-29T12:00:00Z";

#[test]
fn the_first_fetch_is_the_last_12_months_in_pages() {
    let mut zoe = Player::new(lichess("zoe"));
    let starts = hourly(1200, JANUARY_29);
    let site = lichess_with(starts.clone());
    let asked = zoe.fetch(FetchKind::Check, &site);
    assert_eq!(asked[0], Ask::Joined);
    let first = LichessAsk {
        speeds: Speed::ALL.to_vec(),
        since: Some(time("2025-01-30T12:00:00Z")),
        until: None,
        most_games: 250,
    };
    assert_eq!(asked[1], Ask::Lichess(first.clone()));
    let second = LichessAsk {
        until: Some(starts[249] - SignedDuration::from_millis(1)),
        ..first
    };
    assert_eq!(asked[2], Ask::Lichess(second));
    assert_eq!(asked.len(), 5);
    assert_eq!(zoe.games(), 1000);
    assert_eq!(zoe.stored("kept_from"), Some(starts[999]));
    assert_eq!(zoe.stored("checked_at"), Some(time(NOW)));

    // The rest, and then there is nothing older.
    let asked = zoe.fetch(FetchKind::Older, &site);
    let until = Some(starts[999] - SignedDuration::from_millis(1));
    assert_eq!((asked.len(), page(&asked[0]).until), (1, until));
    assert_eq!(zoe.games(), 1200);
    let year_before: Zoned = starts[999].to_zoned(jiff::tz::TimeZone::UTC);
    let year_before = year_before.saturating_sub(jiff::ToSpan::years(1));
    assert_eq!(zoe.stored("kept_from"), Some(year_before.timestamp()));
}

#[test]
fn a_fetch_says_how_far_it_has_come() {
    let mut zoe = Player::new(lichess("zoe"));
    let site = lichess_with(hourly(300, JANUARY_29));
    let mut fetching = zoe.start(FetchKind::Check);
    assert_eq!(fetching.most_games(), Some(1000));
    let mut games = vec![];
    while let Some(ask) = fetching.next().cloned() {
        let answer = site(&ask);
        zoe.trainer.take_answer(&mut fetching, answer).unwrap();
        games.push(fetching.games());
    }
    assert_eq!(games, [0, 250, 300]);
    zoe.calendar.advance(1);
    assert_eq!(zoe.start(FetchKind::Check).most_games(), None);
}

#[test]
fn a_page_with_more_than_was_asked_for_is_full() {
    let mut zoe = Player::new(lichess("zoe"));
    let starts = hourly(300, JANUARY_29);
    let site = lichess_with(starts.clone());
    let asked = zoe.fetch(FetchKind::Check, |ask| match ask {
        Ask::Lichess(ask) if ask.until.is_none() => site(&Ask::Lichess(LichessAsk {
            most_games: 254,
            ..ask.clone()
        })),
        ask => site(ask),
    });
    assert_eq!(asked.len(), 3);
    let until = starts[253] - SignedDuration::from_millis(1);
    assert_eq!(page(&asked[2]).until, Some(until));
    assert_eq!(zoe.games(), 300);
}

#[test]
fn a_first_fetch_without_games_is_complete() {
    let mut zoe = Player::new(lichess("zoe"));
    let asked = zoe.fetch(FetchKind::Check, lichess_with(vec![]));
    assert_eq!(asked.len(), 2);
    let year_ago = Some(time("2025-01-30T12:00:00Z"));
    assert_eq!(zoe.stored("kept_from"), year_ago);
    assert_eq!(zoe.stored("checked_at"), Some(time(NOW)));
}

#[test]
fn an_account_whose_first_month_is_not_known_can_be_fetched() {
    let mut zoe = Player::new(lichess("zoe"));
    let site = lichess_with(hourly(3, JANUARY_29));
    let unknown = |ask: &Ask| match ask {
        Ask::Joined => Answer::Joined(None),
        ask => site(ask),
    };
    zoe.fetch(FetchKind::Check, unknown);
    assert_eq!(zoe.games(), 3);
    // It may have older games.
    assert_eq!(zoe.fetch(FetchKind::Older, unknown)[0], Ask::Joined);
}

#[test]
fn a_check_asks_from_a_day_before_the_last() {
    let mut zoe = Player::new(lichess("zoe"));
    let starts = hourly(48, JANUARY_29);
    zoe.fetch(FetchKind::Check, lichess_with(starts.clone()));
    zoe.calendar.advance(2);
    // One that was going on during the check, and a new one.
    let more = ["2026-01-30T11:59:00Z", "2026-01-31T10:00:00Z"].map(time);
    let site = lichess_with([starts, more.to_vec()].concat());
    let asked = zoe.fetch(FetchKind::Check, site);
    let since = Some(time("2026-01-29T12:00:00Z"));
    assert_eq!((asked.len(), page(&asked[0]).since), (1, since));
    assert_eq!(zoe.games(), 50);
    assert_eq!(zoe.stored("checked_at"), Some(time("2026-02-01T12:00:00Z")));
    let year_ago = Some(time("2025-01-30T12:00:00Z"));
    assert_eq!(zoe.stored("kept_from"), year_ago);
}

#[test]
fn a_check_after_a_long_time_gets_more_than_1000_games() {
    let mut zoe = Player::new(lichess("zoe"));
    zoe.fetch(FetchKind::Check, lichess_with(vec![]));
    zoe.calendar.advance(100);
    let site = lichess_with(hourly(1300, "2026-05-09T12:00:00Z"));
    zoe.fetch(FetchKind::Check, site);
    assert_eq!(zoe.games(), 1300);
}

#[test]
fn a_check_broken_off_stores_nothing_and_is_asked_again() {
    let mut zoe = Player::new(lichess("zoe"));
    zoe.fetch(FetchKind::Check, lichess_with(vec![]));
    zoe.calendar.advance(30);
    let site = lichess_with(hourly(400, "2026-02-28T12:00:00Z"));
    let broken_off = zoe.answer(FetchKind::Check, 1, &site);
    assert_eq!(
        (zoe.games(), zoe.stored("checked_at")),
        (0, Some(time(NOW)))
    );

    zoe.calendar.advance(1);
    let asked = zoe.fetch(FetchKind::Check, &site);
    assert_eq!(page(&asked[0]).since, page(&broken_off[0]).since);
    assert_eq!(zoe.games(), 400);
}

#[test]
fn a_page_that_does_not_say_where_it_ends_is_not_taken_for_the_last() {
    let mut zoe = Player::new(lichess("zoe"));
    zoe.fetch(FetchKind::Check, lichess_with(vec![]));
    zoe.calendar.advance(30);
    let site = lichess_with(hourly(400, "2026-02-28T12:00:00Z"));
    let asked = zoe.fetch(FetchKind::Check, |ask| match site(ask) {
        Answer::Lichess { games, lines, .. } => Answer::Lichess {
            games,
            lines,
            oldest_start: None,
        },
        other => other,
    });
    assert_eq!(asked.len(), 1);
    assert_eq!(zoe.stored("checked_at"), Some(time(NOW)));
}

/// Whether each ask of the next check is for Daily games only.
fn daily_asks(player: &mut Player, site: impl Fn(&Ask) -> Answer) -> Vec<bool> {
    let asked = player.fetch(FetchKind::Check, site);
    let is_daily = |ask| page(ask).speeds == [Speed::Daily];
    asked.iter().map(is_daily).collect()
}

#[test]
fn daily_games_are_asked_for_at_every_check_or_once_a_week() {
    let mut zoe = Player::new(lichess("zoe"));
    // It started 80 days before the check it is found in.
    let slow = (time("2025-11-19T12:00:00Z"), Speed::Daily);
    zoe.fetch(FetchKind::Check, lichess_with(vec![]));
    zoe.calendar.advance(6);
    assert_eq!(daily_asks(&mut zoe, lichess_with(vec![])), [false]);
    zoe.calendar.advance(1);
    assert_eq!(daily_asks(&mut zoe, lichess_with(vec![])), [false, true]);
    zoe.calendar.advance(1);
    assert_eq!(daily_asks(&mut zoe, lichess_with(vec![])), [false]);
    zoe.calendar.advance(6);
    let site = lichess_with_speeds(vec![slow]);
    let asked = zoe.fetch(FetchKind::Check, &site);
    let since = Some(time("2025-11-15T12:00:00Z"));
    assert_eq!((asked.len(), page(&asked[1]).since), (2, since));
    assert_eq!(zoe.games(), 1);
    zoe.calendar.advance(1);
    assert_eq!(daily_asks(&mut zoe, &site), [false, true]);
}

/// As Chess.com answers about blitz games, so many in each month. The `ETag` of
/// a month changes with their number.
fn chess_com_with(months: &[(&str, usize)]) -> impl Fn(&Ask) -> Answer + use<> {
    let months: BTreeMap<String, usize> = months
        .iter()
        .map(|&(month, games)| (month.to_owned(), games))
        .collect();
    move |ask| match ask {
        Ask::Months => Answer::Months(months.keys().rev().cloned().collect()),
        Ask::Month { month, etag } => {
            let count = months[month];
            let now = Some(format!("W/\"{count}\""));
            if *etag == now {
                return Answer::Unchanged;
            }
            let first = time(&format!("{month}-01T00:00:00Z"));
            let game = |minute| {
                let ended_at = first + SignedDuration::from_mins(minute);
                fetched_game(Speed::Blitz, &ended_at.to_string())
            };
            Answer::Month {
                games: (0..count as i64).map(game).collect(),
                etag: now,
            }
        }
        other => panic!("not for Chess.com: {other:?}"),
    }
}

/// The months asked for, and `""` for the list of them.
fn months(asked: &[Ask]) -> Vec<&str> {
    let month = |ask| match ask {
        &Ask::Months => "",
        Ask::Month { month, .. } => month,
        other => panic!("not for Chess.com: {other:?}"),
    };
    asked.iter().map(month).collect()
}

fn listed(per_month: usize) -> Vec<(&'static str, usize)> {
    [
        "2024-06", "2024-12", "2025-01", "2025-02", "2025-03", "2025-04", "2025-05", "2025-06",
        "2025-07", "2025-08", "2025-09", "2025-10", "2025-11", "2025-12", "2026-01",
    ]
    .map(|month| (month, per_month))
    .to_vec()
}

#[test]
fn the_first_fetch_takes_whole_months_and_stops_after_1000_games() {
    let mut adam = Player::new(chess_com("adam"));
    let site = chess_com_with(&listed(600));
    let asked = adam.fetch(FetchKind::Check, &site);
    assert_eq!(months(&asked), ["", "2026-01", "2025-12"]);
    assert_eq!(adam.games(), 1200);
    let december = Some(time("2025-12-01T00:00:00Z"));
    assert_eq!(adam.stored("kept_from"), december);
    assert_eq!(adam.stored("checked_at"), Some(time(NOW)));
    let first = adam.trainer.first_month(&adam.account).unwrap();
    assert_eq!(first.as_deref(), Some("2024-06"));
}

#[test]
fn few_games_on_chess_com_are_fetched_to_the_start_of_the_12_months() {
    let mut adam = Player::new(chess_com("adam"));
    let site = chess_com_with(&listed(1));
    let asked = adam.fetch(FetchKind::Check, &site);
    let asked = months(&asked);
    assert_eq!(
        (asked.len(), asked[1], asked[13]),
        (14, "2026-01", "2025-01")
    );
    let january = Some(time("2025-01-01T00:00:00Z"));
    assert_eq!(adam.stored("kept_from"), january);

    // No games from July to November, which is no hole.
    let asked = adam.fetch(FetchKind::Older, &site);
    assert_eq!(months(&asked), ["", "2024-12", "2024-06"]);
    let year_before = Some(time("2024-01-01T00:00:00Z"));
    assert_eq!(adam.stored("kept_from"), year_before);
    adam.calendar.advance(1);
    let older = adam
        .trainer
        .start_game_fetch(&adam.account, FetchKind::Older);
    assert!(older.unwrap().is_none(), "nothing is older");
}

#[test]
fn a_first_fetch_on_chess_com_without_months_is_complete() {
    let mut adam = Player::new(chess_com("adam"));
    let asked = adam.fetch(FetchKind::Check, chess_com_with(&[]));
    assert_eq!(months(&asked), [""]);
    let january = Some(time("2025-01-01T00:00:00Z"));
    assert_eq!(adam.stored("kept_from"), january);
    assert_eq!(adam.stored("checked_at"), Some(time(NOW)));
    assert!(!may_start(&mut adam, FetchKind::Older), "nothing is older");

    // The first games come in the month after.
    adam.calendar.advance(20);
    adam.fetch(FetchKind::Check, chess_com_with(&[("2026-02", 3)]));
    assert_eq!(adam.games(), 3);
    let first = adam.trainer.first_month(&adam.account).unwrap();
    assert_eq!(first.as_deref(), Some("2026-02"));
}

#[test]
fn a_fetch_broken_off_keeps_the_months_that_are_done() {
    let mut adam = Player::new(chess_com("adam"));
    let site = chess_com_with(&listed(1));
    let asked = adam.answer(FetchKind::Check, 3, &site);
    assert_eq!(months(&asked), ["", "2026-01", "2025-12"]);
    let december = Some(time("2025-12-01T00:00:00Z"));
    assert_eq!(adam.stored("kept_from"), december);

    let asked = adam.fetch(FetchKind::Older, &site);
    assert_eq!(months(&asked)[..2], ["", "2025-11"]);
    assert_eq!(asked.len(), 13, "from November 2025 back to December 2024");
}

#[test]
fn a_check_sends_the_etag_and_keeps_the_games_when_nothing_is_new() {
    let mut adam = Player::new(chess_com("adam"));
    let mut played = listed(1);
    let site = chess_com_with(&played);
    adam.fetch(FetchKind::Check, &site);
    adam.calendar.advance(1);
    let asked = adam.fetch(FetchKind::Check, &site);
    let january = Ask::Month {
        month: "2026-01".into(),
        etag: Some("W/\"1\"".into()),
    };
    assert_eq!(asked, [january]);
    assert_eq!(adam.games(), 13);
    let day_after = Some(time("2026-01-31T12:00:00Z"));
    assert_eq!(adam.stored("checked_at"), day_after);

    adam.calendar.advance_minutes(10);
    played.last_mut().unwrap().1 = 3;
    adam.fetch(FetchKind::Check, chess_com_with(&played));
    assert_eq!(adam.games(), 15);
}

#[test]
fn a_month_without_an_etag_is_asked_for_without_one() {
    let mut adam = Player::new(chess_com("adam"));
    let site = chess_com_with(&listed(1));
    let without = |ask: &Ask| match site(ask) {
        Answer::Month { games, .. } => Answer::Month { games, etag: None },
        other => other,
    };
    adam.fetch(FetchKind::Check, without);
    adam.calendar.advance(1);
    let january = Ask::Month {
        month: "2026-01".into(),
        etag: None,
    };
    assert_eq!(adam.fetch(FetchKind::Check, without), [january]);
}

#[test]
fn a_new_month_is_found_in_the_list_and_the_last_one_is_fetched_to_its_end() {
    let mut adam = Player::new(chess_com("adam"));
    let mut played = listed(1);
    adam.fetch(FetchKind::Check, chess_com_with(&played));
    // 30 April. No games in March.
    adam.calendar.advance(90);
    played.last_mut().unwrap().1 = 2;
    played.extend([("2026-02", 1), ("2026-04", 1)]);
    let site = chess_com_with(&played);
    let asked = adam.answer(FetchKind::Check, 2, &site);
    assert_eq!(months(&asked), ["", "2026-01"]);
    assert_eq!(adam.stored("checked_at"), Some(time(NOW)), "not to its end");

    adam.calendar.advance_minutes(10);
    let asked = adam.fetch(FetchKind::Check, &site);
    assert_eq!(months(&asked), ["", "2026-02", "2026-04"]);
    assert_eq!(adam.games(), 16);
    let at_the_end = Some(time("2026-04-30T12:10:00Z"));
    assert_eq!(adam.stored("checked_at"), at_the_end);

    adam.calendar.advance_minutes(10);
    let asked = adam.fetch(FetchKind::Check, &site);
    assert_eq!(months(&asked), ["2026-04"], "the others are over");
}

#[test]
fn a_month_that_did_not_change_can_be_kept_for_good() {
    let mut adam = Player::new(chess_com("adam"));
    let mut played = listed(1);
    adam.fetch(FetchKind::Check, chess_com_with(&played));
    played.push(("2026-02", 1));
    let site = chess_com_with(&played);
    adam.calendar.advance(3);
    let asked = adam.fetch(FetchKind::Check, &site);
    assert_eq!(months(&asked), ["", "2026-01", "2026-02"]);
    // The first day of February has not been over for 48 hours before.
    adam.calendar.advance(1);
    let asked = adam.fetch(FetchKind::Check, &site);
    assert_eq!(months(&asked), ["2026-01", "2026-02"]);
    adam.calendar.advance(1);
    let asked = adam.fetch(FetchKind::Check, &site);
    assert_eq!(months(&asked), ["2026-02"]);
}

#[test]
fn older_games_pass_over_months_kept_for_good() {
    let mut adam = Player::new(chess_com("adam"));
    let site = chess_com_with(&listed(1));
    let account = adam.account.clone();
    adam.answer(FetchKind::Check, 2, &site);
    let early = [fetched_game(Speed::Blitz, "2025-11-05T12:00:00Z")];
    adam.trainer
        .keep_month(&account, "2025-11", &early)
        .unwrap();
    let asked = adam.fetch(FetchKind::Older, &site);
    assert_eq!(months(&asked)[..3], ["", "2025-12", "2025-10"]);
    let year_before = Some(time("2025-01-01T00:00:00Z"));
    assert_eq!(adam.stored("kept_from"), year_before);
}

fn oslo(at: &str) -> Zoned {
    format!("{at}[Europe/Oslo]").parse().unwrap()
}

#[test]
fn a_check_counts_for_the_day_also_when_it_fails() {
    static NOW: LazyLock<Mutex<Zoned>> = LazyLock::new(|| Mutex::new(oslo("2026-01-30T23:30")));
    let mut trainer = Trainer::open(Environment {
        clock: Box::new(|| NOW.lock().unwrap().clone()),
        ..environment(":memory:")
    })
    .unwrap();
    let zoe = lichess("zoe");
    trainer.add_account(&zoe).unwrap();
    assert_eq!(
        trainer.accounts_to_check().unwrap(),
        std::slice::from_ref(&zoe)
    );
    // It gets no answer.
    let fetching = trainer.start_game_fetch(&zoe, FetchKind::Check).unwrap();
    assert!(fetching.is_some());
    drop(fetching);
    assert_eq!(trainer.accounts_to_check().unwrap(), []);
    *NOW.lock().unwrap() = oslo("2026-01-31T00:30");
    assert_eq!(trainer.accounts_to_check().unwrap(), [zoe]);
}

fn may_start(player: &mut Player, kind: FetchKind) -> bool {
    let fetching = player.trainer.start_game_fetch(&player.account, kind);
    fetching.unwrap().is_some()
}

#[test]
fn the_player_waits_10_minutes_between_checks_and_1_between_older_games() {
    let mut zoe = Player::new(lichess("zoe"));
    let other = lichess("other");
    zoe.trainer.add_account(&other).unwrap();
    assert!(!may_start(&mut zoe, FetchKind::Older), "nothing is fetched");
    zoe.fetch(FetchKind::Check, lichess_with(vec![]));
    zoe.calendar.advance_minutes(9);
    assert!(!may_start(&mut zoe, FetchKind::Check));
    let of_other = zoe.trainer.start_game_fetch(&other, FetchKind::Check);
    assert!(of_other.unwrap().is_some(), "each has its own wait");
    assert!(may_start(&mut zoe, FetchKind::Older));
    assert!(!may_start(&mut zoe, FetchKind::Older));
    zoe.calendar.advance_minutes(1);
    assert!(may_start(&mut zoe, FetchKind::Older));
    assert!(may_start(&mut zoe, FetchKind::Check));
}

#[test]
fn a_clock_that_was_wrong_does_not_stop_the_checks() {
    let mut zoe = Player::new(lichess("zoe"));
    let site = lichess_with(hourly(5, JANUARY_29));
    zoe.fetch(FetchKind::Check, lichess_with(vec![]));
    for column in ["tried_at", "older_at", "checked_at", "daily_at"] {
        zoe.set(column, "2027-01-30T12:00:00Z");
    }
    let zoe_only = [zoe.account.clone()];
    assert_eq!(zoe.trainer.accounts_to_check().unwrap(), zoe_only);
    assert!(may_start(&mut zoe, FetchKind::Older));
    // How far the games go is not known, so all of them are asked for.
    let asked = zoe.fetch(FetchKind::Check, &site);
    let since = Some(time("2025-01-29T12:00:00Z"));
    assert_eq!((asked.len(), page(&asked[0]).since), (2, since));
    assert_eq!(
        (zoe.games(), zoe.stored("checked_at")),
        (5, Some(time(NOW)))
    );

    zoe.calendar.advance(1);
    zoe.set("kept_from", "2027-01-30T12:00:00Z");
    assert_eq!(zoe.start(FetchKind::Check).most_games(), Some(1000));
}

#[test]
fn a_month_kept_for_good_by_a_wrong_clock_is_asked_for_again() {
    let mut adam = Player::new(chess_com("adam"));
    adam.fetch(FetchKind::Check, chess_com_with(&listed(1)));
    let connection = rusqlite::Connection::open(&adam.database).unwrap();
    connection
        .execute("UPDATE kept_month SET for_good = 1", ())
        .unwrap();
    adam.calendar.advance(1);
    let asked = adam.fetch(FetchKind::Check, chess_com_with(&listed(1)));
    assert_eq!(months(&asked), ["2026-01"]);
}

#[test]
fn an_account_removed_meanwhile_stores_nothing() {
    let site = lichess_with(hourly(300, JANUARY_29));
    for is_added_again in [false, true] {
        let mut zoe = Player::new(lichess("zoe"));
        let mut fetching = zoe.start(FetchKind::Check);
        for _ in 0..2 {
            let answer = site(fetching.next().unwrap());
            zoe.trainer.take_answer(&mut fetching, answer).unwrap();
        }
        assert_eq!(zoe.games(), 250);
        zoe.trainer.remove_account(&zoe.account).unwrap();
        if is_added_again {
            zoe.trainer.add_account(&zoe.account).unwrap();
        }
        let answer = site(fetching.next().unwrap());
        zoe.trainer.take_answer(&mut fetching, answer).unwrap();
        assert_eq!(fetching.next(), None);
        assert_eq!(zoe.games(), 0);
        // Those before the page would be missing.
        assert!(!is_added_again || zoe.stored("kept_from").is_none());
        assert_eq!(may_start(&mut zoe, FetchKind::Check), is_added_again);
    }
}

#[test]
fn only_the_first_account_is_ticked() {
    let mut trainer = common::trainer();
    let (zoe, adam) = (lichess("zoe"), chess_com("adam"));
    trainer.add_account(&zoe).unwrap();
    trainer.add_account(&adam).unwrap();
    trainer.add_account(&zoe).unwrap();
    assert_eq!(trainer.check_question().unwrap(), None);
    assert_eq!(
        trainer.accounts_to_check().unwrap(),
        std::slice::from_ref(&zoe)
    );
    trainer.set_kept_up_to_date(&zoe, false).unwrap();
    trainer.set_kept_up_to_date(&adam, true).unwrap();
    assert_eq!(trainer.accounts_to_check().unwrap(), [adam]);
}

/// Opens a database in `folder` that version 0.6.0 left with these Accounts.
fn upgraded(accounts: &[Account], folder: &tempfile::TempDir) -> Trainer {
    let database = folder.path().join("progress.sqlite");
    let mut trainer = Trainer::open(environment(&database)).unwrap();
    for account in accounts {
        trainer.add_account(account).unwrap();
    }
    drop(trainer);
    back_to_0_6_0(&rusqlite::Connection::open(&database).unwrap());
    Trainer::open(environment(&database)).unwrap()
}

#[test]
fn those_who_upgrade_are_asked_once() {
    let (zoe, adam) = (lichess("zoe"), chess_com("adam"));
    let folder = || tempfile::tempdir().unwrap();
    let folders = [folder(), folder(), folder(), folder(), folder()];
    assert_eq!(upgraded(&[], &folders[0]).check_question().unwrap(), None);

    let mut one = upgraded(std::slice::from_ref(&zoe), &folders[1]);
    let question = one.check_question().unwrap();
    assert_eq!(question, Some(vec![(zoe.clone(), true)]));
    assert_eq!(one.accounts_to_check().unwrap(), [], "not answered");
    one.answer_check_question(std::slice::from_ref(&zoe))
        .unwrap();
    assert_eq!(one.check_question().unwrap(), None);
    assert_eq!(one.accounts_to_check().unwrap(), std::slice::from_ref(&zoe));

    let both = [zoe.clone(), adam.clone()];
    let mut two = upgraded(&both, &folders[2]);
    let question = two.check_question().unwrap();
    let unticked = both.clone().map(|account| (account, false));
    assert_eq!(question, Some(unticked.to_vec()));
    two.answer_check_question(&[]).unwrap();
    assert_eq!(two.check_question().unwrap(), None);
    assert_eq!(two.accounts_to_check().unwrap(), []);

    // A checkbox in the settings answers it too.
    let mut two = upgraded(&both, &folders[3]);
    two.set_kept_up_to_date(&adam, true).unwrap();
    assert_eq!(two.check_question().unwrap(), None);
    assert_eq!(two.accounts_to_check().unwrap(), [adam]);

    // There is nobody left to ask about.
    let mut none = upgraded(std::slice::from_ref(&zoe), &folders[4]);
    none.remove_account(&zoe).unwrap();
    assert_eq!(none.check_question().unwrap(), None);
}
