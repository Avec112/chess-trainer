#![allow(dead_code, reason = "each test file uses only some helpers")]

use std::{
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use jiff::{ToSpan, Zoned, tz::TimeZone};

use trainer::{
    Account, Amount, Answer, Ask, Content, Ending, Environment, FetchKind, FetchedGame, GameResult,
    SessionView, Side, Speed, Trainer, TrainerError, Turn,
};

fn noon(year: i16, month: i8, day: i8) -> Zoned {
    let noon = jiff::civil::date(year, month, day).at(12, 0, 0, 0);
    noon.to_zoned(TimeZone::UTC).unwrap()
}

pub fn environment(database: impl Into<PathBuf>) -> Environment {
    Environment {
        clock: Box::new(|| noon(2026, 1, 1)),
        seed: 1,
        database: database.into(),
    }
}

/// A Trainer with the content that ships in the app and no saved progress.
pub fn trainer() -> Trainer {
    Trainer::open(environment(":memory:")).unwrap()
}

/// The same, for a player who wants to learn whole Lines.
pub fn trainer_with_whole_lines() -> Trainer {
    let mut trainer = trainer();
    trainer.set_amount(Amount::Everything).unwrap();
    trainer
}

/// The Opening files that ship in the app, in the same order.
pub const SHIPPED_OPENINGS: &[&str] = &[
    include_str!("../../../../content/italian-game.toml"),
    include_str!("../../../../content/e4-other-replies.toml"),
    include_str!("../../../../content/ruy-lopez.toml"),
    include_str!("../../../../content/scotch-game.toml"),
    include_str!("../../../../content/vienna-game.toml"),
    include_str!("../../../../content/four-knights-game.toml"),
    include_str!("../../../../content/bishops-opening.toml"),
    include_str!("../../../../content/kings-gambit.toml"),
    include_str!("../../../../content/queens-gambit.toml"),
    include_str!("../../../../content/london-system.toml"),
    include_str!("../../../../content/jobava-london.toml"),
    include_str!("../../../../content/stonewall-attack.toml"),
    include_str!("../../../../content/english-opening.toml"),
    include_str!("../../../../content/englund-gambit.toml"),
    include_str!("../../../../content/d4-other-replies.toml"),
    include_str!("../../../../content/philidor-defense.toml"),
    include_str!("../../../../content/petrovs-defense.toml"),
    include_str!("../../../../content/alapin-variation.toml"),
    include_str!("../../../../content/kings-pawn-game.toml"),
    include_str!("../../../../content/scandinavian-defense.toml"),
    include_str!("../../../../content/caro-kann-defense.toml"),
    include_str!("../../../../content/french-defense.toml"),
    include_str!("../../../../content/pirc-defense.toml"),
    include_str!("../../../../content/modern-defense.toml"),
    include_str!("../../../../content/hippopotamus-defense.toml"),
    include_str!("../../../../content/sicilian-defense.toml"),
    include_str!("../../../../content/queens-pawn-game.toml"),
    include_str!("../../../../content/slav-defense.toml"),
    include_str!("../../../../content/kings-indian-defense.toml"),
    include_str!("../../../../content/nimzo-indian-defense.toml"),
    include_str!("../../../../content/dutch-defense.toml"),
    include_str!("../../../../content/c4-replies.toml"),
    include_str!("../../../../content/nf3-replies.toml"),
    include_str!("../../../../content/e3-replies.toml"),
    include_str!("../../../../content/g3-replies.toml"),
    include_str!("../../../../content/b3-replies.toml"),
    include_str!("../../../../content/f4-replies.toml"),
    include_str!("../../../../content/b4-replies.toml"),
    include_str!("../../../../content/nc3-replies.toml"),
    include_str!("../../../../content/g4-replies.toml"),
    include_str!("../../../../content/d3-replies.toml"),
    include_str!("../../../../content/nh3-replies.toml"),
];

/// A Trainer with the given content files instead of the shipped ones.
pub fn trainer_with(files: &[&str]) -> Result<Trainer, TrainerError> {
    let content = Content {
        openings: files,
        ..Content::default()
    };
    Trainer::with_content(environment(":memory:"), content)
}

/// A Trainer with the given content files and frequencies.
pub fn trainer_with_frequencies(files: &[&str], frequencies: &str) -> Trainer {
    let content = Content {
        openings: files,
        frequencies: Some(frequencies),
        ..Content::default()
    };
    Trainer::with_content(environment(":memory:"), content).unwrap()
}

/// An Opening file for `side` with one Line per entry in `lines`.
/// Moves are separated by spaces and all get an explanation.
/// The Opening's id is the first Line's moves.
pub fn opening(side: &str, lines: &[(&str, &str)]) -> String {
    let group = if side == "white" {
        "white"
    } else {
        "black-vs-e4"
    };
    let mut file = format!(
        "id = \"{}\"
name = \"Test\"
eco = \"A00\"\narticle = \"https://en.wikipedia.org/wiki/Test\"\nside = \"{side}\"\ngroup = \"{group}\"\nshows = 1\ndescription = \"About.\"\n",
        lines[0].1
    );
    for (id, moves) in lines {
        let moves: Vec<_> = moves
            .split(' ')
            .map(|san| format!("[\"{san}\", \"Why.\"]"))
            .collect();
        file += &format!(
            "[[lines]]\nid = \"{id}\"\nname = \"Test\"\nmoves = [{}]\n",
            moves.join(", ")
        );
    }
    file
}

/// An Opening file with one Line and more fields before its Lines. Its id is `e4`.
pub fn opening_with(fields: &str) -> String {
    opening("white", &[("a", "e4")]).replacen("[[lines]]", &format!("{fields}\n[[lines]]"), 1)
}

/// Two Openings for White that share a place in the course, and one for Black.
pub fn trainer_with_shared_place() -> Trainer {
    let open = opening(
        "white",
        &[
            ("knight", "e4 e5 Nf3 Nc6 Bc4"),
            ("philidor", "e4 e5 Nf3 d6 d4"),
        ],
    );
    let others = opening(
        "white",
        &[
            ("sicilian", "e4 c5 Nf3"),
            ("queen-back", "e4 d5 exd5 Qxd5 Nc3 Qd8 d4"),
            ("queen-side", "e4 d5 exd5 Qxd5 Nc3 Qa5 d4"),
            ("french", "e4 e6 d4"),
        ],
    );
    let black = opening("black", &[("reply", "d4 d5")]);
    let frequencies = "
        [positions.e4]
        beginner = { games = 1000, moves = { e5 = 600, d5 = 130, c5 = 90, e6 = 80 } }
        [positions.\"e4 e5 Nf3\"]
        beginner = { games = 1000, moves = { Nc6 = 600, d6 = 200 } }
        [positions.\"e4 d5 exd5 Qxd5 Nc3\"]
        beginner = { games = 1000, moves = { Qd8 = 300, Qa5 = 500 } }";
    let course = "openings = [['e4 e5 Nf3 Nc6 Bc4', 'e4 c5 Nf3'], ['d4 d5']]";
    let content = Content {
        openings: &[&open, &others, &black],
        frequencies: Some(frequencies),
        course: Some(course),
        ..Content::default()
    };
    Trainer::with_content(environment(":memory:"), content).unwrap()
}

/// The Lines of the Opening `e4 a5 d4` share a place with five more common ones,
/// so none of them is suggested.
pub fn trainer_with_unsuggested_opening() -> Trainer {
    let open = opening(
        "white",
        &["Nc6", "d6", "Nf6", "Bc5", "Qe7"]
            .map(|reply| (reply, format!("e4 e5 Nf3 {reply} d4")))
            .each_ref()
            .map(|(id, moves)| (*id, moves.as_str())),
    );
    let other = opening("white", &[("rare", "e4 a5 d4")]);
    let content = Content {
        openings: &[&open, &other],
        frequencies: Some(
            "[positions.e4]\nbeginner = { games = 1000, moves = { e5 = 900, a5 = 0 } }
            [positions.\"e4 e5 Nf3\"]
            beginner = { games = 1000, moves = { Nc6 = 5, d6 = 4, Nf6 = 3, Bc5 = 2, Qe7 = 1 } }",
        ),
        course: Some("openings = [['e4 e5 Nf3 Nc6 d4', 'e4 a5 d4']]"),
        ..Content::default()
    };
    Trainer::with_content(environment(":memory:"), content).unwrap()
}

/// Plays the move the arrow points out, whoever is to move.
pub fn follow_arrow(trainer: &mut Trainer, view: &SessionView) -> SessionView {
    let next = view.next_move.as_ref().unwrap();
    match view.turn {
        Turn::Player => trainer.play_move(&next.from, &next.to).unwrap().session,
        Turn::Opponent => trainer.play_opponent_move().unwrap(),
        Turn::Complete => panic!("a complete line has no next move"),
    }
}

/// Learns a Line from start to end and returns the last view.
pub fn learn(trainer: &mut Trainer, line: &str) -> SessionView {
    let mut view = trainer.start_learning(line).unwrap();
    while view.turn != Turn::Complete {
        view = follow_arrow(trainer, &view);
    }
    view
}

/// Plays a session to its end by reacting to the opponent's moves, and returns
/// every view along the way. The player has one correct move in each position.
pub fn play_from_memory(trainer: &mut Trainer, started: SessionView) -> Vec<SessionView> {
    let tree = trainer.opening(&started.opening).unwrap().tree.clone();
    let mut node = &tree[0];
    let mut views = vec![started];
    loop {
        let view = match views[views.len() - 1].turn {
            Turn::Player => {
                assert_eq!(node.children.len(), 1);
                let next = tree[node.children[0]].position.last_move.as_ref().unwrap();
                trainer.play_move(&next.from, &next.to).unwrap().session
            }
            Turn::Opponent => trainer.play_opponent_move().unwrap(),
            Turn::Complete => return views,
        };
        node = node
            .children
            .iter()
            .map(|&child| &tree[child])
            .find(|child| child.position == view.position)
            .unwrap();
        views.push(view);
    }
}

/// A calendar the test moves forward by hand.
#[derive(Clone)]
pub struct Calendar(Arc<Mutex<Zoned>>);

impl Calendar {
    pub fn starting_in_january() -> Self {
        Self(Arc::new(Mutex::new(noon(2026, 1, 30))))
    }

    pub fn advance(&self, days: i32) {
        let mut now = self.0.lock().unwrap();
        *now = &*now + days.days();
    }

    pub fn advance_minutes(&self, minutes: i64) {
        let mut now = self.0.lock().unwrap();
        *now = &*now + minutes.minutes();
    }

    pub fn environment(&self, database: &Path) -> Environment {
        let now = self.0.clone();
        Environment {
            clock: Box::new(move || now.lock().unwrap().clone()),
            ..environment(database)
        }
    }

    pub fn open(&self, database: &Path) -> Trainer {
        Trainer::open(self.environment(database)).unwrap()
    }
}

/// A drawn game that lasted a move. The address says its Speed and when it ended.
pub fn fetched_game(speed: Speed, ended_at: &str) -> FetchedGame {
    FetchedGame {
        address: format!("https://example.test/{ended_at}/{}", speed.name()),
        ended_at: ended_at.parse().unwrap(),
        speed,
        side: Side::Black,
        result: GameResult::Drawn,
        ending: Ending::Other,
        rating: None,
        opponent_rating: None,
        opening: None,
        moves: "e4 e5".into(),
    }
}

/// Checks an Account for new games, and the site answers with these. They must be
/// too few to fill a page.
pub fn check(trainer: &mut Trainer, account: &Account, mut games: Vec<FetchedGame>) {
    let started = trainer.start_game_fetch(account, FetchKind::Check).unwrap();
    let mut fetching = started.expect("it is not too early");
    let month_of = |game: &FetchedGame| game.ended_at.to_string()[..7].to_owned();
    while let Some(ask) = fetching.next().cloned() {
        let answer = match ask {
            Ask::Joined => Answer::Joined(None),
            Ask::Lichess(_) => Answer::Lichess {
                lines: games.len(),
                games: std::mem::take(&mut games),
                oldest_start: None,
            },
            Ask::Months => Answer::Months(games.iter().map(month_of).collect()),
            Ask::Month { month, .. } => Answer::Month {
                games: games
                    .extract_if(.., |game| month_of(game) == month)
                    .collect(),
                etag: None,
            },
        };
        trainer.take_answer(&mut fetching, answer).unwrap();
    }
}

/// Takes a database back to how version 0.6.0 left it. Tests that go further
/// back begin with this.
pub fn back_to_0_6_0(connection: &rusqlite::Connection) {
    connection
        .execute_batch(
            "DROP TABLE planned_day;
             ALTER TABLE settings DROP COLUMN region;
             DROP TABLE focus;
             DROP TABLE kept_month;
             DROP TABLE kept_game;
             CREATE TABLE kept_month (
                account_id INTEGER NOT NULL REFERENCES account (id),
                month TEXT NOT NULL,
                PRIMARY KEY (account_id, month)
             ) STRICT;
             CREATE TABLE kept_game (
                account_id INTEGER NOT NULL REFERENCES account (id),
                month TEXT NOT NULL,
                ended_at INTEGER NOT NULL,
                speed TEXT NOT NULL,
                is_white INTEGER NOT NULL,
                result TEXT NOT NULL,
                moves TEXT NOT NULL,
                PRIMARY KEY (account_id, ended_at)
             ) STRICT;
             ALTER TABLE account DROP COLUMN is_kept_up_to_date;
             ALTER TABLE account DROP COLUMN tried_at;
             ALTER TABLE account DROP COLUMN checked_at;
             ALTER TABLE account DROP COLUMN older_at;
             ALTER TABLE account DROP COLUMN daily_at;
             ALTER TABLE account DROP COLUMN kept_from;
             ALTER TABLE settings DROP COLUMN checks_answered;
             DROP TABLE play_on_help;
             ALTER TABLE settings DROP COLUMN maia_asked_at;
             ALTER TABLE settings DROP COLUMN maia_failures;
             ALTER TABLE account DROP COLUMN is_shown;
             ALTER TABLE settings DROP COLUMN shown_speed;
             CREATE TABLE game_count (
                account_id INTEGER NOT NULL REFERENCES account (id),
                opening_id TEXT,
                left_at INTEGER,
                name TEXT,
                is_white INTEGER,
                first_move TEXT,
                won INTEGER NOT NULL,
                drawn INTEGER NOT NULL,
                lost INTEGER NOT NULL,
                month TEXT
             ) STRICT;
             CREATE TABLE game_departure (
                account_id INTEGER NOT NULL REFERENCES account (id),
                opening_id TEXT NOT NULL,
                position TEXT NOT NULL,
                move TEXT NOT NULL,
                games INTEGER NOT NULL,
                after_learning INTEGER NOT NULL,
                reached INTEGER NOT NULL,
                month TEXT
             ) STRICT;
             ALTER TABLE account ADD COLUMN counted_on TEXT;
             ALTER TABLE account ADD COLUMN counted_with TEXT;
             ALTER TABLE settings ADD COLUMN games_period TEXT NOT NULL DEFAULT 'last-3-months';
             PRAGMA user_version = 28;",
        )
        .unwrap();
}
