//! Progress on disk.

use std::{fs, path::Path};

use jiff::civil::Date;
use rusqlite::{Connection, OptionalExtension, TransactionBehavior};

use crate::TrainerError;

/// Each entry upgrades the database by one schema version.
/// Never change an entry after a release: add a new one.
const MIGRATIONS: &[&str] = &[
    "CREATE TABLE learned_line (
        line_id TEXT PRIMARY KEY,
        learned_on TEXT NOT NULL
    ) STRICT",
    "ALTER TABLE learned_line ADD COLUMN wrong_moves INTEGER NOT NULL DEFAULT 0",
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

    /// Learning a Line again keeps the first date.
    pub(crate) fn add_learned_line(&self, line_id: &str, today: Date) -> Result<(), TrainerError> {
        self.connection.execute(
            "INSERT INTO learned_line (line_id, learned_on) VALUES (?1, ?2)
             ON CONFLICT (line_id) DO NOTHING",
            (line_id, today.to_string()),
        )?;
        Ok(())
    }

    pub(crate) fn add_wrong_move(&self, line_id: &str) -> Result<(), TrainerError> {
        self.connection.execute(
            "UPDATE learned_line SET wrong_moves = wrong_moves + 1 WHERE line_id = ?1",
            [line_id],
        )?;
        Ok(())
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
}
