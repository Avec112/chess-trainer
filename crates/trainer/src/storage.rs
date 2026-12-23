//! Progress and settings on disk.

use std::{fs, path::Path};

use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior, types::Type};

use crate::{Level, TrainerError, schedule::Schedule};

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

    /// Learning a Line again keeps the first date and the schedule.
    pub(crate) fn add_learned_line(
        &self,
        line_id: &str,
        today: Date,
        schedule: Schedule,
    ) -> Result<(), TrainerError> {
        self.connection.execute(
            "INSERT INTO learned_line (line_id, learned_on, interval_days, due_on)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (line_id) DO NOTHING",
            (
                line_id,
                today.to_string(),
                schedule.interval_days,
                schedule.due_on.to_string(),
            ),
        )?;
        Ok(())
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
                        due_on: due_on.parse().map_err(|error| {
                            rusqlite::Error::FromSqlConversionFailure(
                                1,
                                Type::Text,
                                Box::new(error),
                            )
                        })?,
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

    pub(crate) fn remove_progress(&self) -> Result<(), TrainerError> {
        self.connection.execute("DELETE FROM learned_line", ())?;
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

    pub(crate) fn level(&self) -> Result<Level, TrainerError> {
        let level = self
            .connection
            .query_row("SELECT level FROM settings", (), |row| {
                let name: String = row.get(0)?;
                Level::from_name(&name).ok_or_else(|| {
                    rusqlite::Error::FromSqlConversionFailure(
                        0,
                        Type::Text,
                        format!("there is no level called {name}").into(),
                    )
                })
            })?;
        Ok(level)
    }

    pub(crate) fn set_level(&self, level: Level) -> Result<(), TrainerError> {
        self.connection
            .execute("UPDATE settings SET level = ?1", [level.name()])?;
        Ok(())
    }
}
