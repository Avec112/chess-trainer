//! Progress and settings on disk.

use std::{
    collections::{HashMap, HashSet},
    fs,
    path::Path,
};

use jiff::{Timestamp, civil::Date};
use rusqlite::{Connection, OptionalExtension, Row, TransactionBehavior, types::Type};

use crate::{
    Account, AgainstE4, Amount, Ending, ExerciseKind, FetchedGame, FocusItem, Gain, GameResult,
    Help, Level, Look, Mode, Motif, OpponentHelp, PlannedDay, PlayOnHelp, Score, Selection, Side,
    Site, Speed, Strength, TrainerError, TurningPoint,
    exercise::{Exercise, Standing},
    fetching::{FetchKind, Fetching, KeptMonth, Known, Taken, TakenMonth, is_over},
    pack::{Fetched, LastFetch},
    round::LastTry,
    schedule::Schedule,
    session::{LONGEST_PAUSE_MILLIS, Session},
    snapshot::Snapshot,
    turning_point::StoredTurningPoint,
};

/// A game that is gone through.
pub(crate) struct GoneThrough {
    pub(crate) id: i64,
    pub(crate) account: Account,
    pub(crate) speed: Speed,
    pub(crate) ended_at: Timestamp,
}

/// A first try at an Exercise in a session.
pub(crate) struct ExerciseTry {
    pub(crate) exercise_id: String,
    pub(crate) motif: Motif,
    pub(crate) tried_on: Date,
    pub(crate) is_right: bool,
    pub(crate) millis: u32,
}

/// A completed Line.
pub(crate) struct LineTry {
    pub(crate) line_id: String,
    pub(crate) completed_on: Date,
    pub(crate) is_learn: bool,
    pub(crate) millis: u32,
}

/// A first try at a Snapshot in a session.
pub(crate) struct SnapshotTry {
    pub(crate) opening_id: String,
    pub(crate) tried_on: Date,
    pub(crate) millis: u32,
}

/// Each entry upgrades the database by one schema version.
/// Never change an entry after a release: add a new one.
const MIGRATIONS: &[&str] = &[
    "CREATE TABLE learned_line (
        line_id TEXT PRIMARY KEY,
        learned_on TEXT NOT NULL
    ) STRICT",
    "ALTER TABLE learned_line ADD COLUMN wrong_moves INTEGER NOT NULL DEFAULT 0",
    // Lines learned before there was a schedule are Due the day after.
    "ALTER TABLE learned_line ADD COLUMN interval_days INTEGER NOT NULL DEFAULT 1;
     ALTER TABLE learned_line ADD COLUMN due_on TEXT NOT NULL DEFAULT '';
     UPDATE learned_line SET due_on = date(learned_on, '+1 day')",
    // Always holds exactly one row.
    "CREATE TABLE settings (
        id INTEGER PRIMARY KEY CHECK (id = 1),
        sound_on INTEGER NOT NULL DEFAULT 1
     ) STRICT;
     INSERT INTO settings DEFAULT VALUES",
    "ALTER TABLE settings ADD COLUMN update_checks_on INTEGER NOT NULL DEFAULT 1",
    "ALTER TABLE settings ADD COLUMN level TEXT NOT NULL DEFAULT 'beginner'",
    // `learned_to` counts moves by White and Black. Lines learned before it
    // existed have none, and are learned to the end.
    "ALTER TABLE settings ADD COLUMN amount TEXT NOT NULL DEFAULT 'follow-level';
     ALTER TABLE learned_line ADD COLUMN learned_to INTEGER",
    // The sites see no difference between upper and lower case.
    "CREATE TABLE account (
        id INTEGER PRIMARY KEY,
        site TEXT NOT NULL,
        username TEXT NOT NULL COLLATE NOCASE,
        UNIQUE (site, username)
     ) STRICT",
    // These Lines became longer after version 0.1.2. Its players learned them to
    // the end they had then.
    "UPDATE learned_line SET learned_to = 8 WHERE learned_to IS NULL AND line_id IN (
        'kings-pawn-scholars-mate',
        'kings-pawn-kings-gambit',
        'queens-pawn-london',
        'scandinavian-nf3',
        'scandinavian-e5');
     UPDATE learned_line SET learned_to = 9 WHERE learned_to IS NULL AND line_id IN (
        'italian-philidor',
        'queens-gambit-accepted',
        'ruy-lopez-steinitz');
     UPDATE learned_line SET learned_to = 10 WHERE learned_to IS NULL AND line_id IN (
        'caro-kann-exchange',
        'queens-pawn-queens-gambit-declined',
        'queens-pawn-colle');
     UPDATE learned_line SET learned_to = 11 WHERE learned_to IS NULL AND line_id IN (
        'ruy-lopez-berlin',
        'london-c5',
        'italian-fried-liver',
        'queens-gambit-accepted-b5',
        'queens-gambit-slav',
        'ruy-lopez-morphy');
     UPDATE learned_line SET learned_to = 12 WHERE learned_to IS NULL AND line_id IN (
        'caro-kann-classical',
        'kings-pawn-ruy-lopez');
     UPDATE learned_line SET learned_to = 13 WHERE learned_to IS NULL AND line_id IN (
        'italian-polerio')",
    // Rows with an `opening_id` are about an Opening in the app, and the others
    // about one it lacks.
    "ALTER TABLE account ADD COLUMN counted_on TEXT;
     CREATE TABLE game_count (
        account_id INTEGER NOT NULL REFERENCES account (id),
        opening_id TEXT,
        left_at INTEGER,
        name TEXT,
        is_white INTEGER,
        first_move TEXT,
        won INTEGER NOT NULL,
        drawn INTEGER NOT NULL,
        lost INTEGER NOT NULL
     ) STRICT",
    // The player's first try at a Snapshot in each session, in order.
    "CREATE TABLE snapshot_try (
        id INTEGER PRIMARY KEY,
        opening_id TEXT NOT NULL,
        position TEXT NOT NULL,
        tried_on TEXT NOT NULL,
        is_right INTEGER NOT NULL,
        millis INTEGER NOT NULL
     ) STRICT",
    // `seen_on` is when the player last started Learn or Practice of the Line,
    // and `lines_seen_on` the last of those days for the Lines through the
    // position, before the try. Without a date it is not known.
    "ALTER TABLE learned_line ADD COLUMN seen_on TEXT;
     ALTER TABLE snapshot_try ADD COLUMN lines_seen_on TEXT",
    // Where the player left the Lines of an Opening, and what they played there.
    "CREATE TABLE game_departure (
        account_id INTEGER NOT NULL REFERENCES account (id),
        opening_id TEXT NOT NULL,
        position TEXT NOT NULL,
        move TEXT NOT NULL,
        games INTEGER NOT NULL,
        after_learning INTEGER NOT NULL,
        reached INTEGER NOT NULL
     ) STRICT",
    // The month of the games, such as '2026-12'. Unknown for those counted before.
    "ALTER TABLE settings ADD COLUMN games_period TEXT NOT NULL DEFAULT 'last-3-months';
     ALTER TABLE game_count ADD COLUMN month TEXT;
     ALTER TABLE game_departure ADD COLUMN month TEXT",
    // The version whose news the player read last. Empty if they have read none.
    "ALTER TABLE settings ADD COLUMN news_read TEXT NOT NULL DEFAULT ''",
    // The player's first try at an Exercise in each session, in order. An id may
    // be used by several Motifs.
    "CREATE TABLE exercise_try (
        id INTEGER PRIMARY KEY,
        exercise_id TEXT NOT NULL,
        motif TEXT NOT NULL,
        tried_on TEXT NOT NULL,
        is_right INTEGER NOT NULL,
        millis INTEGER NOT NULL
     ) STRICT",
    // The Packs the player has fetched, and when they last asked for one.
    "CREATE TABLE pack (
        name TEXT PRIMARY KEY,
        rows TEXT NOT NULL
     ) STRICT;
     ALTER TABLE settings ADD COLUMN pack_asked_at TEXT;
     ALTER TABLE settings ADD COLUMN pack_failures INTEGER NOT NULL DEFAULT 0",
    // The names of the piece set and the board. Empty until the player chooses.
    "ALTER TABLE settings ADD COLUMN pieces TEXT NOT NULL DEFAULT '';
     ALTER TABLE settings ADD COLUMN board TEXT NOT NULL DEFAULT ''",
    // The games the Engine has gone through, and the Turning Points in them.
    // Only the Account and the end, in milliseconds since 1970, tell a game from
    // another. The id of a Turning Point is never used again, since the tries at
    // its Exercise are stored by it. `start` is the position before the
    // opponent's last move, or before the player's move if it is the first of
    // the game.
    "CREATE TABLE game_gone_through (
        id INTEGER PRIMARY KEY,
        account_id INTEGER NOT NULL REFERENCES account (id),
        ended_at INTEGER NOT NULL,
        UNIQUE (account_id, ended_at)
     ) STRICT;
     CREATE TABLE turning_point (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        game_id INTEGER NOT NULL REFERENCES game_gone_through (id),
        move_number INTEGER NOT NULL,
        start TEXT NOT NULL,
        opponent_move TEXT,
        played TEXT NOT NULL,
        best_line TEXT NOT NULL,
        answer_line TEXT NOT NULL,
        chance_before INTEGER NOT NULL,
        chance_after INTEGER NOT NULL,
        missed INTEGER NOT NULL,
        gain TEXT,
        exercise TEXT
     ) STRICT",
    // When the player last asked for the Engine, as for a Pack.
    "ALTER TABLE settings ADD COLUMN engine_asked_at TEXT;
     ALTER TABLE settings ADD COLUMN engine_failures INTEGER NOT NULL DEFAULT 0",
    // The Engine's score for the player with the best move, and after the move
    // they played: hundredths of a pawn, or the moves until mate, negative when
    // the player is the one mated. Neither for those stored before.
    "ALTER TABLE turning_point ADD COLUMN pawns_before INTEGER;
     ALTER TABLE turning_point ADD COLUMN mate_before INTEGER;
     ALTER TABLE turning_point ADD COLUMN pawns_after INTEGER;
     ALTER TABLE turning_point ADD COLUMN mate_after INTEGER",
    // Which games Turning Points uses. Games gone through before they had a
    // Speed were in no release, and are removed with the tries at their
    // Exercises. `first_month` is for Chess.com, as are the months in
    // `kept_month`, which are never fetched again. `kept_game` has their games.
    "DELETE FROM exercise_try WHERE motif = 'your-games';
     DROP TABLE turning_point;
     DROP TABLE game_gone_through;
     CREATE TABLE game_gone_through (
        id INTEGER PRIMARY KEY,
        account_id INTEGER NOT NULL REFERENCES account (id),
        ended_at INTEGER NOT NULL,
        speed TEXT NOT NULL,
        UNIQUE (account_id, ended_at)
     ) STRICT;
     CREATE TABLE turning_point (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        game_id INTEGER NOT NULL REFERENCES game_gone_through (id),
        move_number INTEGER NOT NULL,
        start TEXT NOT NULL,
        opponent_move TEXT,
        played TEXT NOT NULL,
        best_line TEXT NOT NULL,
        answer_line TEXT NOT NULL,
        chance_before INTEGER NOT NULL,
        chance_after INTEGER NOT NULL,
        missed INTEGER NOT NULL,
        gain TEXT,
        exercise TEXT,
        pawns_before INTEGER,
        mate_before INTEGER,
        pawns_after INTEGER,
        mate_after INTEGER
     ) STRICT;
     ALTER TABLE account ADD COLUMN in_selection INTEGER NOT NULL DEFAULT 1;
     ALTER TABLE account ADD COLUMN first_month TEXT;
     ALTER TABLE settings ADD COLUMN selection_speeds TEXT NOT NULL DEFAULT 'blitz rapid';
     ALTER TABLE settings ADD COLUMN selection_from TEXT;
     ALTER TABLE settings ADD COLUMN selection_to TEXT;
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
     ) STRICT",
    // Empty until the player chooses.
    "ALTER TABLE settings ADD COLUMN engine_cores INTEGER",
    "ALTER TABLE settings ADD COLUMN theme TEXT NOT NULL DEFAULT '';
     ALTER TABLE settings ADD COLUMN mode TEXT NOT NULL DEFAULT ''",
    // The one theme the player had chosen stays for both dark and light.
    "ALTER TABLE settings RENAME COLUMN theme TO dark_theme;
     ALTER TABLE settings ADD COLUMN light_theme TEXT NOT NULL DEFAULT '';
     UPDATE settings SET light_theme = dark_theme",
    "ALTER TABLE settings ADD COLUMN against_e4 TEXT NOT NULL DEFAULT 'scandinavian-defense'",
    // Identifies the Openings the games were counted with. Unknown for those
    // counted before.
    "ALTER TABLE account ADD COLUMN counted_with TEXT",
    // Each Line completed, in order, and the day the player began to train. Those
    // who trained before there was a log began with the first they trained.
    // Without that, `began_on` is empty until the app has opened.
    "CREATE TABLE line_try (
        id INTEGER PRIMARY KEY,
        line_id TEXT NOT NULL,
        completed_on TEXT NOT NULL,
        mode TEXT NOT NULL,
        is_retry INTEGER NOT NULL,
        wrong_moves INTEGER NOT NULL,
        millis INTEGER NOT NULL
     ) STRICT;
     ALTER TABLE settings ADD COLUMN began_on TEXT;
     UPDATE settings SET began_on = (SELECT min(day) FROM (
        SELECT learned_on AS day FROM learned_line
        UNION ALL SELECT tried_on FROM snapshot_try
        UNION ALL SELECT tried_on FROM exercise_try))",
    // Games are kept from both sites, with all the app may need of them. Those
    // kept before lack some of it, and are fetched again. Times are in
    // milliseconds since 1970. The unbroken period of an Account goes from
    // `kept_from` to `checked_at`, which is when the last check that succeeded
    // began. `tried_at` is the last check, also a failed one, `older_at` the last
    // time older games were asked for, and `daily_at` the last ask for Daily
    // games. `month` is of Chess.com only. What was counted in advance goes away,
    // since the kept games are counted when they are shown.
    "DROP TABLE kept_game;
     DROP TABLE kept_month;
     CREATE TABLE kept_month (
        account_id INTEGER NOT NULL REFERENCES account (id),
        month TEXT NOT NULL,
        for_good INTEGER NOT NULL,
        etag TEXT,
        PRIMARY KEY (account_id, month)
     ) STRICT;
     CREATE TABLE kept_game (
        account_id INTEGER NOT NULL REFERENCES account (id),
        address TEXT NOT NULL,
        month TEXT,
        ended_at INTEGER NOT NULL,
        speed TEXT NOT NULL,
        is_white INTEGER NOT NULL,
        result TEXT NOT NULL,
        ending TEXT NOT NULL,
        rating INTEGER,
        opponent_rating INTEGER,
        opening TEXT,
        moves TEXT NOT NULL,
        PRIMARY KEY (account_id, address)
     ) STRICT;
     ALTER TABLE account ADD COLUMN is_kept_up_to_date INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE account ADD COLUMN tried_at INTEGER;
     ALTER TABLE account ADD COLUMN checked_at INTEGER;
     ALTER TABLE account ADD COLUMN older_at INTEGER;
     ALTER TABLE account ADD COLUMN daily_at INTEGER;
     ALTER TABLE account ADD COLUMN kept_from INTEGER;
     ALTER TABLE settings ADD COLUMN checks_answered INTEGER NOT NULL DEFAULT 1;
     UPDATE settings SET checks_answered = NOT EXISTS (SELECT 1 FROM account);
     DROP TABLE game_count;
     DROP TABLE game_departure;
     ALTER TABLE account DROP COLUMN counted_on;
     ALTER TABLE account DROP COLUMN counted_with;
     ALTER TABLE settings DROP COLUMN games_period",
    // The Account and the Speed the player chose to see. No Account is marked
    // until then. The mark goes away with the Account, since ids are used again.
    "ALTER TABLE account ADD COLUMN is_shown INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE settings ADD COLUMN shown_speed TEXT",
    // What the player has chosen to focus on and what is turned down, in that
    // order. `name` is the Opening's id or the Motif's name.
    "CREATE TABLE focus (
        id INTEGER PRIMARY KEY,
        kind TEXT NOT NULL,
        name TEXT NOT NULL,
        is_turned_down INTEGER NOT NULL,
        UNIQUE (kind, name)
     ) STRICT",
    // Empty while the player follows the computer.
    "ALTER TABLE settings ADD COLUMN region TEXT NOT NULL DEFAULT ''",
    // The days of the week the player plans to train, 1 for Monday.
    "CREATE TABLE planned_day (
        weekday INTEGER PRIMARY KEY CHECK (weekday BETWEEN 1 AND 7),
        time TEXT CHECK (time IS NULL OR time IS strftime('%H:%M', time))
     ) STRICT",
    "ALTER TABLE settings ADD COLUMN engine_plays INTEGER NOT NULL DEFAULT 1",
    "ALTER TABLE settings DROP COLUMN engine_plays;
     CREATE TABLE play_on_help (
        place TEXT PRIMARY KEY,
        opponent TEXT NOT NULL,
        strength TEXT NOT NULL,
        shows_own INTEGER NOT NULL
     ) STRICT;
     INSERT INTO play_on_help VALUES
        ('complete', 'play', 'level', 0),
        ('turning-points', 'show', 'best', 0)",
    "ALTER TABLE settings ADD COLUMN maia_asked_at TEXT;
     ALTER TABLE settings ADD COLUMN maia_failures INTEGER NOT NULL DEFAULT 0",
];

pub(crate) struct Storage {
    connection: Connection,
}

impl Storage {
    pub(crate) fn open(database: &Path) -> Result<Self, TrainerError> {
        if let Some(folder) = database.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut connection = Connection::open(database)?;
        // Lock first, so two copies of the app cannot both run the migrations.
        let transaction = connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
        let version: u32 =
            transaction.pragma_query_value(None, "user_version", |row| row.get(0))?;
        let version = version as usize;
        if version > MIGRATIONS.len() {
            return Err(TrainerError::NewerProgress);
        }
        for migration in &MIGRATIONS[version..] {
            transaction.execute_batch(migration)?;
        }
        transaction.pragma_update(None, "user_version", MIGRATIONS.len() as u32)?;
        transaction.commit()?;
        Ok(Self { connection })
    }

    /// Changes nothing if the player has begun already.
    pub(crate) fn begin(&self, today: Date) -> Result<(), TrainerError> {
        self.connection.execute(
            "UPDATE settings SET began_on = ?1 WHERE began_on IS NULL",
            [today.to_string()],
        )?;
        Ok(())
    }

    pub(crate) fn began_on(&self) -> Result<Date, TrainerError> {
        let day: String =
            self.connection
                .query_row("SELECT began_on FROM settings", (), |row| row.get(0))?;
        Ok(read_date(0, &day)?)
    }

    /// Learning a Line again keeps the first date. It also keeps the schedule,
    /// unless the player got further than before.
    pub(crate) fn add_learned_line(
        &self,
        line_id: &str,
        learned_to: usize,
        today: Date,
        schedule: Schedule,
    ) -> Result<(), TrainerError> {
        self.connection.execute(
            "INSERT INTO learned_line
                 (line_id, learned_on, interval_days, due_on, learned_to, seen_on)
             VALUES (?1, ?2, ?3, ?4, ?5, ?2)
             ON CONFLICT (line_id) DO UPDATE
             SET interval_days = excluded.interval_days,
                 due_on = excluded.due_on,
                 learned_to = excluded.learned_to
             WHERE excluded.learned_to > learned_line.learned_to",
            (
                line_id,
                today.to_string(),
                schedule.interval_days,
                schedule.due_on.to_string(),
                learned_to as u32,
            ),
        )?;
        Ok(())
    }

    /// Changes nothing if the Line is not learned.
    pub(crate) fn set_seen(&self, line_id: &str, today: Date) -> Result<(), TrainerError> {
        self.connection.execute(
            "UPDATE learned_line SET seen_on = ?2 WHERE line_id = ?1",
            (line_id, today.to_string()),
        )?;
        Ok(())
    }

    /// When a Learned Line was last seen, if that is known.
    pub(crate) fn seen_on(&self, line_id: &str) -> Result<Option<Date>, TrainerError> {
        let seen_on: Option<String> = self.connection.query_row(
            "SELECT seen_on FROM learned_line WHERE line_id = ?1",
            [line_id],
            |row| row.get(0),
        )?;
        Ok(seen_on.map(|date| read_date(0, &date)).transpose()?)
    }

    pub(crate) fn add_wrong_move(
        &self,
        line_id: &str,
        schedule: Schedule,
    ) -> Result<(), TrainerError> {
        self.connection.execute(
            "UPDATE learned_line
             SET wrong_moves = wrong_moves + 1, interval_days = ?2, due_on = ?3
             WHERE line_id = ?1",
            (line_id, schedule.interval_days, schedule.due_on.to_string()),
        )?;
        Ok(())
    }

    pub(crate) fn set_schedule(
        &self,
        line_id: &str,
        schedule: Schedule,
    ) -> Result<(), TrainerError> {
        self.connection.execute(
            "UPDATE learned_line SET interval_days = ?2, due_on = ?3 WHERE line_id = ?1",
            (line_id, schedule.interval_days, schedule.due_on.to_string()),
        )?;
        Ok(())
    }

    /// `None` if the Line is not learned.
    pub(crate) fn schedule(&self, line_id: &str) -> Result<Option<Schedule>, TrainerError> {
        let schedule = self
            .connection
            .query_row(
                "SELECT interval_days, due_on FROM learned_line WHERE line_id = ?1",
                [line_id],
                |row| {
                    let due_on: String = row.get(1)?;
                    Ok(Schedule {
                        interval_days: row.get(0)?,
                        due_on: read_date(1, &due_on)?,
                    })
                },
            )
            .optional()?;
        Ok(schedule)
    }

    pub(crate) fn wrong_moves(&self, line_id: &str) -> Result<u32, TrainerError> {
        let wrong_moves = self
            .connection
            .query_row(
                "SELECT wrong_moves FROM learned_line WHERE line_id = ?1",
                [line_id],
                |row| row.get(0),
            )
            .optional()?;
        Ok(wrong_moves.unwrap_or(0))
    }

    pub(crate) fn learned_lines(&self) -> Result<Vec<String>, TrainerError> {
        let mut query = self
            .connection
            .prepare("SELECT line_id FROM learned_line ORDER BY line_id")?;
        let lines = query
            .query_map((), |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(lines)
    }

    /// How far each Learned Line is learned, in moves by White and Black.
    /// `None` means to the end.
    pub(crate) fn learned_to(&self) -> Result<HashMap<String, Option<usize>>, TrainerError> {
        let mut query = self
            .connection
            .prepare("SELECT line_id, learned_to FROM learned_line")?;
        let lines = query
            .query_map((), |row| {
                let step: Option<u32> = row.get(1)?;
                Ok((row.get(0)?, step.map(|step| step as usize)))
            })?
            .collect::<Result<_, _>>()?;
        Ok(lines)
    }

    /// The player begins again today.
    pub(crate) fn remove_progress(&self, today: Date) -> Result<(), TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute("DELETE FROM learned_line", ())?;
        transaction.execute("DELETE FROM line_try", ())?;
        transaction.execute("DELETE FROM snapshot_try", ())?;
        transaction.execute("DELETE FROM exercise_try", ())?;
        transaction.execute("UPDATE settings SET began_on = ?1", [today.to_string()])?;
        transaction.commit()?;
        Ok(())
    }

    /// Logs a completed Line. `is_retry` is whether it had returned in the same
    /// session after a Wrong Move.
    pub(crate) fn add_line_try(
        &self,
        session: &Session,
        today: Date,
        is_retry: bool,
    ) -> Result<(), TrainerError> {
        let mode = match session.mode {
            Mode::Learn => "learn",
            Mode::Practice => "practice",
            Mode::Snapshot => return Ok(()),
        };
        self.connection.execute(
            "INSERT INTO line_try
                 (line_id, completed_on, mode, is_retry, wrong_moves, millis)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (
                &session.line_id,
                today.to_string(),
                mode,
                is_retry,
                session.wrong_moves,
                session.millis,
            ),
        )?;
        Ok(())
    }

    pub(crate) fn add_snapshot_try(
        &self,
        snapshot: &Snapshot,
        lines_seen_on: Option<Date>,
        today: Date,
        is_right: bool,
        millis: u32,
    ) -> Result<(), TrainerError> {
        self.connection.execute(
            "INSERT INTO snapshot_try
                 (opening_id, position, tried_on, is_right, millis, lines_seen_on)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            (
                &snapshot.opening_id,
                &snapshot.position,
                today.to_string(),
                is_right,
                millis,
                lines_seen_on.map(|date| date.to_string()),
            ),
        )?;
        Ok(())
    }

    /// The last try at each Snapshot, by Opening and position.
    pub(crate) fn last_snapshot_tries(
        &self,
    ) -> Result<HashMap<(String, String), LastTry>, TrainerError> {
        let mut query = self.connection.prepare(
            "SELECT opening_id, position, tried_on, is_right FROM snapshot_try
             WHERE id IN (SELECT max(id) FROM snapshot_try GROUP BY opening_id, position)",
        )?;
        let tries = query
            .query_map((), |row| {
                let tried_on: String = row.get(2)?;
                let last = LastTry {
                    is_right: row.get(3)?,
                    tried_on: read_date(2, &tried_on)?,
                };
                Ok(((row.get(0)?, row.get(1)?), last))
            })?
            .collect::<Result<_, _>>()?;
        Ok(tries)
    }

    pub(crate) fn add_exercise_try(
        &self,
        exercise: &Exercise,
        today: Date,
        is_right: bool,
        millis: u32,
    ) -> Result<(), TrainerError> {
        self.connection.execute(
            "INSERT INTO exercise_try (exercise_id, motif, tried_on, is_right, millis)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            (
                &exercise.id,
                exercise.motif.name(),
                today.to_string(),
                is_right,
                millis,
            ),
        )?;
        Ok(())
    }

    /// Where the player stands with each Exercise they have tried with a Motif,
    /// by id.
    pub(crate) fn exercise_standings(
        &self,
        motif: Motif,
    ) -> Result<HashMap<String, Standing>, TrainerError> {
        let mut query = self.connection.prepare(
            "SELECT exercise_id, tried_on, is_right FROM exercise_try
             WHERE motif = ?1 ORDER BY id",
        )?;
        let mut rows = query.query([motif.name()])?;
        let mut standings = HashMap::new();
        while let Some(row) = rows.next()? {
            let id: String = row.get(0)?;
            let tried_on: String = row.get(1)?;
            let last_try = LastTry {
                is_right: row.get(2)?,
                tried_on: read_date(1, &tried_on)?,
            };
            let standing = Standing::after(standings.get(&id).copied(), last_try);
            standings.insert(id, standing);
        }
        Ok(standings)
    }

    /// Every first try at an Exercise in a session, in order.
    pub(crate) fn exercise_tries(&self) -> Result<Vec<ExerciseTry>, TrainerError> {
        let mut query = self.connection.prepare(
            "SELECT exercise_id, motif, tried_on, is_right, millis FROM exercise_try ORDER BY id",
        )?;
        let tries = query
            .query_map((), |row| {
                let motif = read_name(row, 1, "motif", Motif::from_name)?;
                let tried_on: String = row.get(2)?;
                Ok(ExerciseTry {
                    exercise_id: row.get(0)?,
                    motif,
                    tried_on: read_date(2, &tried_on)?,
                    is_right: row.get(3)?,
                    millis: read_millis(row, 4, motif.moves_to_find())?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(tries)
    }

    /// Every completed Line, in order.
    pub(crate) fn line_tries(&self) -> Result<Vec<LineTry>, TrainerError> {
        let mut query = self.connection.prepare(
            "SELECT line_id, completed_on, mode = 'learn', millis FROM line_try ORDER BY id",
        )?;
        let tries = query
            .query_map((), |row| {
                let completed_on: String = row.get(1)?;
                Ok(LineTry {
                    line_id: row.get(0)?,
                    completed_on: read_date(1, &completed_on)?,
                    is_learn: row.get(2)?,
                    // Its pauses were cut before it was stored.
                    millis: row.get(3)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(tries)
    }

    /// Every first try at a Snapshot in a session, in order.
    pub(crate) fn snapshot_tries(&self) -> Result<Vec<SnapshotTry>, TrainerError> {
        let mut query = self
            .connection
            .prepare("SELECT opening_id, tried_on, millis FROM snapshot_try ORDER BY id")?;
        let tries = query
            .query_map((), |row| {
                let tried_on: String = row.get(1)?;
                Ok(SnapshotTry {
                    opening_id: row.get(0)?,
                    tried_on: read_date(1, &tried_on)?,
                    millis: read_millis(row, 2, 1)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(tries)
    }

    /// The rows of each Pack the player has fetched, by name.
    pub(crate) fn packs(&self) -> Result<Vec<(String, String)>, TrainerError> {
        let mut query = self
            .connection
            .prepare("SELECT name, rows FROM pack ORDER BY name")?;
        let packs = query
            .query_map((), |row| Ok((row.get(0)?, row.get(1)?)))?
            .collect::<Result<_, _>>()?;
        Ok(packs)
    }

    pub(crate) fn add_pack(&self, name: &str, rows: &str) -> Result<(), TrainerError> {
        self.connection.execute(
            "INSERT OR REPLACE INTO pack (name, rows) VALUES (?1, ?2)",
            (name, rows),
        )?;
        Ok(())
    }

    /// `None` if the player has never fetched one.
    pub(crate) fn last_fetch(&self, fetched: Fetched) -> Result<Option<LastFetch>, TrainerError> {
        let name = fetched.name();
        let query = format!("SELECT {name}_asked_at, {name}_failures FROM settings");
        let (asked_at, failures): (Option<String>, u32) =
            self.connection
                .query_row(&query, (), |row| Ok((row.get(0)?, row.get(1)?)))?;
        let read = |asked_at: String| {
            let asked_at = asked_at.parse::<Timestamp>().map_err(|error| {
                rusqlite::Error::FromSqlConversionFailure(0, Type::Text, Box::new(error))
            })?;
            Ok(LastFetch { asked_at, failures })
        };
        asked_at.map(read).transpose()
    }

    pub(crate) fn set_last_fetch(
        &self,
        fetched: Fetched,
        last: LastFetch,
    ) -> Result<(), TrainerError> {
        let name = fetched.name();
        self.connection.execute(
            &format!("UPDATE settings SET {name}_asked_at = ?1, {name}_failures = ?2"),
            (last.asked_at.to_string(), last.failures),
        )?;
        Ok(())
    }

    /// Each with whether it is turned down, the rest being chosen. A row that
    /// cannot be read is left out.
    pub(crate) fn focus(&self) -> Result<Vec<(FocusItem, bool)>, TrainerError> {
        let mut query = self
            .connection
            .prepare("SELECT kind, name, is_turned_down FROM focus ORDER BY id")?;
        let rows = query
            .query_map((), |row| {
                let (kind, name): (String, String) = (row.get(0)?, row.get(1)?);
                let item = match kind.as_str() {
                    "opening" => Some(FocusItem::Opening { id: name }),
                    "motif" => Motif::from_name(&name).map(|motif| FocusItem::Motif { motif }),
                    _ => None,
                };
                Ok(item.zip(Some(row.get(2)?)))
            })?
            .filter_map(Result::transpose)
            .collect::<Result<_, _>>()?;
        Ok(rows)
    }

    /// Keeps the place of what has this state already. Otherwise it goes last.
    pub(crate) fn set_focus(
        &self,
        item: &FocusItem,
        is_turned_down: bool,
    ) -> Result<(), TrainerError> {
        let (kind, name) = focus_key(item);
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute(
            "DELETE FROM focus WHERE kind = ?1 AND name = ?2 AND is_turned_down <> ?3",
            (kind, name, is_turned_down),
        )?;
        transaction.execute(
            "INSERT OR IGNORE INTO focus (kind, name, is_turned_down) VALUES (?1, ?2, ?3)",
            (kind, name, is_turned_down),
        )?;
        transaction.commit()?;
        Ok(())
    }

    pub(crate) fn remove_focus(&self, item: &FocusItem) -> Result<(), TrainerError> {
        self.connection.execute(
            "DELETE FROM focus WHERE kind = ?1 AND name = ?2",
            focus_key(item),
        )?;
        Ok(())
    }

    pub(crate) fn sound_on(&self) -> Result<bool, TrainerError> {
        let on = self
            .connection
            .query_row("SELECT sound_on FROM settings", (), |row| row.get(0))?;
        Ok(on)
    }

    pub(crate) fn set_sound_on(&self, on: bool) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET sound_on = ?1", [on])?;
        Ok(())
    }

    pub(crate) fn look(&self) -> Result<Look, TrainerError> {
        let look = self.connection.query_row(
            "SELECT pieces, board, dark_theme, light_theme, mode FROM settings",
            (),
            |row| {
                Ok(Look {
                    pieces: row.get(0)?,
                    board: row.get(1)?,
                    dark_theme: row.get(2)?,
                    light_theme: row.get(3)?,
                    mode: row.get(4)?,
                })
            },
        )?;
        Ok(look)
    }

    pub(crate) fn set_look(&self, look: &Look) -> Result<(), TrainerError> {
        self.connection.execute(
            "UPDATE settings SET pieces = ?1, board = ?2, dark_theme = ?3, light_theme = ?4, mode = ?5",
            (
                &look.pieces,
                &look.board,
                &look.dark_theme,
                &look.light_theme,
                &look.mode,
            ),
        )?;
        Ok(())
    }

    pub(crate) fn chosen_region(&self) -> Result<String, TrainerError> {
        let region = self
            .connection
            .query_row("SELECT region FROM settings", (), |row| row.get(0))?;
        Ok(region)
    }

    pub(crate) fn set_chosen_region(&self, region: &str) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET region = ?1", [region])?;
        Ok(())
    }

    /// From Monday to Sunday.
    pub(crate) fn planned_days(&self) -> Result<Vec<PlannedDay>, TrainerError> {
        let days = self
            .connection
            .prepare("SELECT weekday, time FROM planned_day ORDER BY weekday")?
            .query_map((), |row| {
                Ok(PlannedDay {
                    weekday: row.get(0)?,
                    time: row.get(1)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(days)
    }

    pub(crate) fn set_planned_days(&self, days: &[PlannedDay]) -> Result<(), TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute("DELETE FROM planned_day", ())?;
        for day in days {
            transaction.execute(
                "INSERT INTO planned_day (weekday, time) VALUES (?1, ?2)",
                (day.weekday, &day.time),
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub(crate) fn news_read(&self) -> Result<String, TrainerError> {
        let version = self
            .connection
            .query_row("SELECT news_read FROM settings", (), |row| row.get(0))?;
        Ok(version)
    }

    pub(crate) fn set_news_read(&self, version: &str) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET news_read = ?1", [version])?;
        Ok(())
    }

    pub(crate) fn update_checks_on(&self) -> Result<bool, TrainerError> {
        let on = self
            .connection
            .query_row("SELECT update_checks_on FROM settings", (), |row| {
                row.get(0)
            })?;
        Ok(on)
    }

    pub(crate) fn set_update_checks_on(&self, on: bool) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET update_checks_on = ?1", [on])?;
        Ok(())
    }

    pub(crate) fn engine_cores(&self) -> Result<Option<u32>, TrainerError> {
        let cores = self
            .connection
            .query_row("SELECT engine_cores FROM settings", (), |row| row.get(0))?;
        Ok(cores)
    }

    pub(crate) fn set_engine_cores(&self, cores: u32) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET engine_cores = ?1", [cores])?;
        Ok(())
    }

    pub(crate) fn play_on_help(&self) -> Result<PlayOnHelp, TrainerError> {
        let help = |place| {
            self.connection.query_row(
                "SELECT opponent, strength, shows_own FROM play_on_help WHERE place = ?1",
                [place],
                |row| {
                    Ok(Help {
                        opponent: read_name(
                            row,
                            0,
                            "help with the opponent",
                            OpponentHelp::from_name,
                        )?,
                        strength: read_name(row, 1, "strength", Strength::from_name)?,
                        shows_own: row.get(2)?,
                    })
                },
            )
        };
        Ok(PlayOnHelp {
            complete: help("complete")?,
            turning_points: help("turning-points")?,
        })
    }

    pub(crate) fn set_play_on_help(&self, help: &PlayOnHelp) -> Result<(), TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        for (place, help) in [
            ("complete", help.complete),
            ("turning-points", help.turning_points),
        ] {
            transaction.execute(
                "UPDATE play_on_help SET opponent = ?2, strength = ?3, shows_own = ?4 WHERE place = ?1",
                (place, help.opponent.name(), help.strength.name(), help.shows_own),
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    pub(crate) fn level(&self) -> Result<Level, TrainerError> {
        self.named_setting("level", Level::from_name)
    }

    pub(crate) fn set_level(&self, level: Level) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET level = ?1", [level.name()])?;
        Ok(())
    }

    pub(crate) fn amount(&self) -> Result<Amount, TrainerError> {
        self.named_setting("amount", Amount::from_name)
    }

    pub(crate) fn set_amount(&self, amount: Amount) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET amount = ?1", [amount.name()])?;
        Ok(())
    }

    pub(crate) fn against_e4(&self) -> Result<AgainstE4, TrainerError> {
        self.named_setting("against_e4", AgainstE4::from_name)
    }

    pub(crate) fn set_against_e4(&self, opening: AgainstE4) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET against_e4 = ?1", [opening.name()])?;
        Ok(())
    }

    pub(crate) fn accounts(&self) -> Result<Vec<Account>, TrainerError> {
        self.accounts_where("TRUE")
    }

    fn accounts_where(&self, condition: &str) -> Result<Vec<Account>, TrainerError> {
        let mut query = self.connection.prepare(&format!(
            "SELECT site, username FROM account WHERE {condition} ORDER BY id"
        ))?;
        let accounts = query
            .query_map((), read_account)?
            .collect::<Result<_, _>>()?;
        Ok(accounts)
    }

    pub(crate) fn selection(&self) -> Result<Selection, TrainerError> {
        let speeds = self.named_setting("selection_speeds", |names| {
            names.split_whitespace().map(Speed::from_name).collect()
        })?;
        let (from_month, to_month) = self.connection.query_row(
            "SELECT selection_from, selection_to FROM settings",
            (),
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        Ok(Selection {
            accounts: self.accounts_where("in_selection")?,
            speeds,
            from_month,
            to_month,
        })
    }

    pub(crate) fn set_selection(&self, selection: &Selection) -> Result<(), TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        transaction.execute("UPDATE account SET in_selection = 0", ())?;
        for account in &selection.accounts {
            transaction.execute(
                "UPDATE account SET in_selection = 1 WHERE site = ?1 AND username = ?2",
                (account.site().name(), account.username()),
            )?;
        }
        let speeds: Vec<_> = Speed::ALL
            .into_iter()
            .filter(|speed| selection.speeds.contains(speed))
            .map(Speed::name)
            .collect();
        transaction.execute(
            "UPDATE settings SET selection_speeds = ?1, selection_from = ?2, selection_to = ?3",
            (speeds.join(" "), &selection.from_month, &selection.to_month),
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Changes nothing if there is no such Account.
    pub(crate) fn set_first_month(
        &self,
        account: &Account,
        month: &str,
    ) -> Result<(), TrainerError> {
        self.connection.execute(
            "UPDATE account SET first_month = ?3 WHERE site = ?1 AND username = ?2",
            (account.site().name(), account.username(), month),
        )?;
        Ok(())
    }

    pub(crate) fn first_month(&self, account: &Account) -> Result<Option<String>, TrainerError> {
        let month = self
            .connection
            .query_row(
                "SELECT first_month FROM account WHERE site = ?1 AND username = ?2",
                (account.site().name(), account.username()),
                |row| row.get(0),
            )
            .optional()?;
        Ok(month.flatten())
    }

    /// The earliest first month known among the ticked Accounts.
    pub(crate) fn earliest_first_month(&self) -> Result<Option<String>, TrainerError> {
        let month = self.connection.query_row(
            "SELECT min(first_month) FROM account WHERE in_selection",
            (),
            |row| row.get(0),
        )?;
        Ok(month)
    }

    pub(crate) fn add_account(&self, account: &Account) -> Result<(), TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        if self.accounts()?.is_empty() {
            transaction.execute(
                "INSERT INTO account (site, username, is_kept_up_to_date) VALUES (?1, ?2, 1)",
                (account.site().name(), account.username()),
            )?;
            self.set_checks_answered()?;
        } else {
            transaction.execute(
                "INSERT INTO account (site, username) VALUES (?1, ?2) ON CONFLICT DO NOTHING",
                (account.site().name(), account.username()),
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Changes nothing if there is no such Account.
    pub(crate) fn set_kept_up_to_date(
        &self,
        account: &Account,
        on: bool,
    ) -> Result<(), TrainerError> {
        self.connection.execute(
            "UPDATE account SET is_kept_up_to_date = ?3 WHERE site = ?1 AND username = ?2",
            (account.site().name(), account.username(), on),
        )?;
        Ok(())
    }

    /// What the player chose to see. `None` until they choose, and when that
    /// Account is removed.
    pub(crate) fn shown(&self) -> Result<Option<(Account, Option<Speed>)>, TrainerError> {
        let shown = self
            .connection
            .query_row(
                "SELECT site, username, shown_speed FROM account, settings WHERE is_shown",
                (),
                |row| {
                    let speed: Option<String> = row.get(2)?;
                    let speed = speed.as_deref().and_then(Speed::from_name);
                    Ok((read_account(row)?, speed))
                },
            )
            .optional()?;
        Ok(shown)
    }

    /// Changes nothing if there is no such Account.
    pub(crate) fn set_shown(
        &self,
        account: &Account,
        speed: Option<Speed>,
    ) -> Result<(), TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        let Some(id) = self.account_id(account)? else {
            return Ok(());
        };
        transaction.execute("UPDATE account SET is_shown = (id = ?1)", [id])?;
        transaction.execute(
            "UPDATE settings SET shown_speed = ?1",
            [speed.map(Speed::name)],
        )?;
        transaction.commit()?;
        Ok(())
    }

    /// Whether the player knows that the app can look for games by itself.
    pub(crate) fn checks_answered(&self) -> Result<bool, TrainerError> {
        let answered =
            self.connection
                .query_row("SELECT checks_answered FROM settings", (), |row| row.get(0))?;
        Ok(answered)
    }

    pub(crate) fn set_checks_answered(&self) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET checks_answered = 1", ())?;
        Ok(())
    }

    /// `None` if there is no such Account.
    pub(crate) fn known(&self, account: &Account) -> Result<Option<Known>, TrainerError> {
        let known = self
            .connection
            .query_row(
                "SELECT first_month, kept_from, checked_at, tried_at, older_at, daily_at,
                        is_kept_up_to_date, EXISTS (SELECT 1 FROM kept_game
                            WHERE account_id = account.id AND speed = 'daily')
                 FROM account WHERE site = ?1 AND username = ?2",
                (account.site().name(), account.username()),
                |row| {
                    let time = |column| -> rusqlite::Result<Option<Timestamp>> {
                        let millis: Option<i64> = row.get(column)?;
                        millis.map(|millis| read_time(column, millis)).transpose()
                    };
                    Ok(Known {
                        first_month: row.get(0)?,
                        kept_from: time(1)?,
                        checked_at: time(2)?,
                        tried_at: time(3)?,
                        older_at: time(4)?,
                        daily_at: time(5)?,
                        is_kept_up_to_date: row.get(6)?,
                        has_daily: row.get(7)?,
                    })
                },
            )
            .optional()?;
        Ok(known)
    }

    /// Notes when games of an Account were asked for.
    pub(crate) fn set_asked(
        &self,
        account: &Account,
        kind: FetchKind,
        now: Timestamp,
    ) -> Result<(), TrainerError> {
        self.connection.execute(
            &format!(
                "UPDATE account SET {} = ?3 WHERE site = ?1 AND username = ?2",
                asked_column(kind)
            ),
            (
                account.site().name(),
                account.username(),
                now.as_millisecond(),
            ),
        )?;
        Ok(())
    }

    /// `false`, and nothing is stored, if the player has removed the Account
    /// since the fetch began, also if it is there again.
    pub(crate) fn save_taken(
        &self,
        fetching: &Fetching,
        taken: &Taken,
        now: Timestamp,
    ) -> Result<bool, TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        let account = &fetching.account;
        let id: Option<i64> = transaction
            .query_row(
                &format!(
                    "SELECT id FROM account WHERE site = ?1 AND username = ?2 AND {} = ?3",
                    asked_column(fetching.kind)
                ),
                (
                    account.site().name(),
                    account.username(),
                    fetching.began.as_millisecond(),
                ),
                |row| row.get(0),
            )
            .optional()?;
        let Some(id) = id else {
            return Ok(false);
        };
        let millis = |at: Option<Timestamp>| at.map(Timestamp::as_millisecond);
        transaction.execute(
            "UPDATE account SET first_month = coalesce(?2, first_month),
                 kept_from = coalesce(?3, kept_from), checked_at = coalesce(?4, checked_at),
                 daily_at = coalesce(?5, daily_at)
             WHERE id = ?1",
            (
                id,
                &taken.first_month,
                millis(taken.kept_from),
                millis(taken.checked_at),
                millis(taken.daily_at),
            ),
        )?;
        add_games(&transaction, id, None, &taken.games)?;
        if let Some(TakenMonth { month, new }) = &taken.month {
            let for_good = is_over(month, now);
            match new {
                Some((games, etag)) => {
                    replace_month(&transaction, id, month, for_good, etag.as_deref(), games)?;
                }
                None => {
                    transaction.execute(
                        "UPDATE kept_month SET for_good = ?3 WHERE account_id = ?1 AND month = ?2",
                        (id, month, for_good),
                    )?;
                }
            }
        }
        transaction.commit()?;
        Ok(true)
    }

    pub(crate) fn remove_account(&self, account: &Account) -> Result<(), TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        if let Some(id) = self.account_id(account)? {
            let games = "SELECT id FROM game_gone_through WHERE account_id = ?1";
            transaction.execute(
                &format!(
                    "DELETE FROM exercise_try WHERE motif = ?2 AND exercise_id IN (
                        SELECT CAST(id AS TEXT) FROM turning_point WHERE game_id IN ({games}))"
                ),
                (id, Motif::YourGames.name()),
            )?;
            transaction.execute(
                &format!("DELETE FROM turning_point WHERE game_id IN ({games})"),
                [id],
            )?;
            transaction.execute("DELETE FROM game_gone_through WHERE account_id = ?1", [id])?;
            transaction.execute("DELETE FROM kept_month WHERE account_id = ?1", [id])?;
            transaction.execute("DELETE FROM kept_game WHERE account_id = ?1", [id])?;
            transaction.execute("DELETE FROM account WHERE id = ?1", [id])?;
        }
        transaction.commit()?;
        Ok(())
    }

    fn account_id(&self, account: &Account) -> Result<Option<i64>, TrainerError> {
        let id = self
            .connection
            .query_row(
                "SELECT id FROM account WHERE site = ?1 AND username = ?2",
                (account.site().name(), account.username()),
                |row| row.get(0),
            )
            .optional()?;
        Ok(id)
    }

    /// The first day each Line was learned.
    pub(crate) fn learned_on(&self) -> Result<HashMap<String, Date>, TrainerError> {
        let mut query = self
            .connection
            .prepare("SELECT line_id, learned_on FROM learned_line")?;
        let lines = query
            .query_map((), |row| {
                let day: String = row.get(1)?;
                Ok((row.get(0)?, read_date(1, &day)?))
            })?
            .collect::<Result<_, _>>()?;
        Ok(lines)
    }

    /// When each game of an Account that is gone through ended, in
    /// milliseconds.
    pub(crate) fn times_gone_through(
        &self,
        account: &Account,
    ) -> Result<HashSet<i64>, TrainerError> {
        let Some(id) = self.account_id(account)? else {
            return Ok(HashSet::new());
        };
        let mut query = self
            .connection
            .prepare("SELECT ended_at FROM game_gone_through WHERE account_id = ?1")?;
        let times = query
            .query_map([id], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        Ok(times)
    }

    pub(crate) fn kept_months(&self, account: &Account) -> Result<Vec<KeptMonth>, TrainerError> {
        let Some(id) = self.account_id(account)? else {
            return Ok(vec![]);
        };
        let mut query = self
            .connection
            .prepare("SELECT month, for_good, etag FROM kept_month WHERE account_id = ?1")?;
        let months = query
            .query_map([id], |row| {
                Ok(KeptMonth {
                    month: row.get(0)?,
                    for_good: row.get(1)?,
                    etag: row.get(2)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(months)
    }

    /// Changes nothing if there is no such Account.
    pub(crate) fn keep_month(
        &self,
        account: &Account,
        month: &str,
        for_good: bool,
        games: &[FetchedGame],
    ) -> Result<(), TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        let Some(id) = self.account_id(account)? else {
            return Ok(());
        };
        replace_month(&transaction, id, month, for_good, None, games)?;
        transaction.commit()?;
        Ok(())
    }

    /// The games kept for an Account, of one month or of all.
    pub(crate) fn kept_games(
        &self,
        account: &Account,
        month: Option<&str>,
    ) -> Result<Vec<FetchedGame>, TrainerError> {
        let Some(id) = self.account_id(account)? else {
            return Ok(Vec::new());
        };
        let mut query = self.connection.prepare(
            "SELECT ended_at, speed, is_white, result, ending, address, rating,
                    opponent_rating, opening, moves
             FROM kept_game WHERE account_id = ?1 AND (?2 IS NULL OR month = ?2)
             ORDER BY ended_at DESC, address",
        )?;
        let games = query
            .query_map((id, month), |row| {
                Ok(FetchedGame {
                    ended_at: read_time(0, row.get(0)?)?,
                    speed: read_name(row, 1, "speed", Speed::from_name)?,
                    side: if row.get(2)? {
                        Side::White
                    } else {
                        Side::Black
                    },
                    result: read_name(row, 3, "result", GameResult::from_name)?,
                    ending: read_name(row, 4, "ending", Ending::from_name)?,
                    address: row.get(5)?,
                    rating: row.get(6)?,
                    opponent_rating: row.get(7)?,
                    opening: row.get(8)?,
                    moves: row.get(9)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(games)
    }

    /// Changes nothing if there is no such Account, or the game is stored already.
    pub(crate) fn add_gone_through(
        &self,
        account: &Account,
        ended_at: Timestamp,
        speed: Speed,
        turning_points: &[TurningPoint],
    ) -> Result<(), TrainerError> {
        let transaction = self.connection.unchecked_transaction()?;
        let Some(account_id) = self.account_id(account)? else {
            return Ok(());
        };
        // shortcut: two games of an Account that ended in the same instant are one, though both are kept; store the address here too if players miss games
        let added = transaction.execute(
            "INSERT INTO game_gone_through (account_id, ended_at, speed) VALUES (?1, ?2, ?3)
             ON CONFLICT DO NOTHING",
            (account_id, ended_at.as_millisecond(), speed.name()),
        )?;
        if added == 0 {
            return Ok(());
        }
        let game_id = transaction.last_insert_rowid();
        for point in turning_points {
            let (pawns_before, mate_before) = columns(point.score_before);
            let (pawns_after, mate_after) = columns(point.score_after);
            transaction.execute(
                "INSERT INTO turning_point
                 (game_id, move_number, start, opponent_move, played, best_line, answer_line,
                  chance_before, chance_after, missed, gain, exercise, pawns_before,
                  mate_before, pawns_after, mate_after)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)",
                (
                    game_id,
                    point.move_number,
                    &point.start,
                    &point.opponent_move,
                    &point.played,
                    point.best_line.join(" "),
                    point.answer_line.join(" "),
                    point.chance_before,
                    point.chance_after,
                    point.missed,
                    point.gain.map(Gain::name),
                    point.exercise.map(ExerciseKind::name),
                    pawns_before,
                    mate_before,
                    pawns_after,
                    mate_after,
                ),
            )?;
        }
        transaction.commit()?;
        Ok(())
    }

    /// Every game that is gone through, the newest first.
    pub(crate) fn games_gone_through(&self) -> Result<Vec<GoneThrough>, TrainerError> {
        let mut query = self.connection.prepare(
            "SELECT site, username, game_gone_through.id, speed, ended_at
             FROM game_gone_through JOIN account ON account.id = account_id
             ORDER BY ended_at DESC, game_gone_through.id DESC",
        )?;
        let games = query
            .query_map((), |row| {
                let speed = read_name(row, 3, "speed", Speed::from_name)?;
                Ok(GoneThrough {
                    id: row.get(2)?,
                    account: read_account(row)?,
                    speed,
                    ended_at: read_time(4, row.get(4)?)?,
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(games)
    }

    /// Every Turning Point, those of the newest game first.
    pub(crate) fn turning_points(&self) -> Result<Vec<StoredTurningPoint>, TrainerError> {
        let mut query = self.connection.prepare(
            "SELECT turning_point.id, game_id, ended_at, move_number, start, opponent_move,
                    played, best_line, answer_line, chance_before, chance_after, missed, gain,
                    exercise, pawns_before, mate_before, pawns_after, mate_after
             FROM turning_point JOIN game_gone_through ON game_gone_through.id = game_id
             ORDER BY ended_at DESC, game_id DESC, turning_point.id",
        )?;
        let points = query
            .query_map((), |row| {
                let line = |column: usize| -> rusqlite::Result<Vec<String>> {
                    let line: String = row.get(column)?;
                    Ok(line.split_whitespace().map(str::to_owned).collect())
                };
                let score = |pawns: usize, mate: usize| -> rusqlite::Result<Option<Score>> {
                    let (pawns, mate): (Option<i32>, Option<i32>) =
                        (row.get(pawns)?, row.get(mate)?);
                    Ok(pawns.map(Score::Pawns).or(mate.map(Score::Mate)))
                };
                let gain: Option<String> = row.get(12)?;
                let exercise: Option<String> = row.get(13)?;
                Ok(StoredTurningPoint {
                    id: row.get(0)?,
                    game_id: row.get(1)?,
                    ended_at: read_time(2, row.get(2)?)?,
                    point: TurningPoint {
                        move_number: row.get(3)?,
                        start: row.get(4)?,
                        opponent_move: row.get(5)?,
                        played: row.get(6)?,
                        best_line: line(7)?,
                        answer_line: line(8)?,
                        chance_before: row.get(9)?,
                        chance_after: row.get(10)?,
                        score_before: score(14, 15)?,
                        score_after: score(16, 17)?,
                        missed: row.get(11)?,
                        gain: gain.as_deref().and_then(Gain::from_name),
                        exercise: exercise.as_deref().and_then(ExerciseKind::from_name),
                    },
                })
            })?
            .collect::<Result<_, _>>()?;
        Ok(points)
    }

    /// A setting stored as the name of a choice.
    fn named_setting<T>(
        &self,
        column: &str,
        from_name: impl Fn(&str) -> Option<T>,
    ) -> Result<T, TrainerError> {
        let query = format!("SELECT {column} FROM settings");
        let setting = self.connection.query_row(&query, (), |row| {
            let name: String = row.get(0)?;
            from_name(&name).ok_or_else(|| {
                rusqlite::Error::FromSqlConversionFailure(
                    0,
                    Type::Text,
                    format!("there is no {column} called {name}").into(),
                )
            })
        })?;
        Ok(setting)
    }
}

/// From a row that starts with the site and the username.
fn read_account(row: &Row) -> rusqlite::Result<Account> {
    let (site, username): (String, String) = (row.get(0)?, row.get(1)?);
    Site::from_name(&site)
        .and_then(|site| Account::new(site, &username))
        .ok_or_else(|| {
            rusqlite::Error::FromSqlConversionFailure(
                0,
                Type::Text,
                format!("there can be no account {username} on {site}").into(),
            )
        })
}

/// A score as it is stored: hundredths of a pawn, or the moves until mate.
fn columns(score: Option<Score>) -> (Option<i32>, Option<i32>) {
    match score {
        Some(Score::Pawns(hundredths)) => (Some(hundredths), None),
        Some(Score::Mate(moves)) => (None, Some(moves)),
        None => (None, None),
    }
}

/// What is stored under the name of one of its `kind`, such as "speed".
fn read_name<T>(
    row: &Row,
    column: usize,
    kind: &str,
    from_name: impl Fn(&str) -> Option<T>,
) -> rusqlite::Result<T> {
    let name: String = row.get(column)?;
    from_name(&name).ok_or_else(|| {
        rusqlite::Error::FromSqlConversionFailure(
            column,
            Type::Text,
            format!("there is no {kind} {name}").into(),
        )
    })
}

/// Where it is noted when games of each kind were asked for.
fn asked_column(kind: FetchKind) -> &'static str {
    match kind {
        FetchKind::Check => "tried_at",
        FetchKind::Older => "older_at",
    }
}

/// Keeps the games of a month of Chess.com in place of those kept before.
fn replace_month(
    connection: &Connection,
    account_id: i64,
    month: &str,
    for_good: bool,
    etag: Option<&str>,
    games: &[FetchedGame],
) -> rusqlite::Result<()> {
    for table in ["kept_month", "kept_game"] {
        connection.execute(
            &format!("DELETE FROM {table} WHERE account_id = ?1 AND month = ?2"),
            (account_id, month),
        )?;
    }
    connection.execute(
        "INSERT INTO kept_month (account_id, month, for_good, etag) VALUES (?1, ?2, ?3, ?4)",
        (account_id, month, for_good, etag),
    )?;
    add_games(connection, account_id, Some(month), games)
}

/// Leaves out those that are kept already.
fn add_games(
    connection: &Connection,
    account_id: i64,
    month: Option<&str>,
    games: &[FetchedGame],
) -> rusqlite::Result<()> {
    let mut insert = connection.prepare(
        "INSERT INTO kept_game
         (account_id, address, month, ended_at, speed, is_white, result, ending, rating,
          opponent_rating, opening, moves)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
         ON CONFLICT DO NOTHING",
    )?;
    for game in games {
        insert.execute((
            account_id,
            &game.address,
            month,
            game.ended_at.as_millisecond(),
            game.speed.name(),
            game.side == Side::White,
            game.result.name(),
            game.ending.name(),
            game.rating,
            game.opponent_rating,
            &game.opening,
            &game.moves,
        ))?;
    }
    Ok(())
}

fn read_time(column: usize, millis: i64) -> rusqlite::Result<Timestamp> {
    Timestamp::from_millisecond(millis).map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(column, Type::Integer, Box::new(error))
    })
}

/// The time for so many moves by the player, each cut to the longest pause.
fn read_millis(row: &Row, column: usize, moves: usize) -> rusqlite::Result<u32> {
    let millis: i64 = row.get(column)?;
    Ok(millis.min(LONGEST_PAUSE_MILLIS * moves as i64) as u32)
}

fn read_date(column: usize, day: &str) -> rusqlite::Result<Date> {
    day.parse().map_err(|error| {
        rusqlite::Error::FromSqlConversionFailure(column, Type::Text, Box::new(error))
    })
}

/// The `kind` and `name` it is stored under.
fn focus_key(item: &FocusItem) -> (&str, &str) {
    match item {
        FocusItem::Opening { id } => ("opening", id),
        FocusItem::Motif { motif } => ("motif", motif.name()),
    }
}
