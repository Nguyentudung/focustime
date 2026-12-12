//! Database file location, opening, and transactional schema migration.

use super::DatabaseError;
use rusqlite::Connection;
use std::{
    env, fs,
    path::{Path, PathBuf},
    time::Duration,
};

/// Returns the database path for this build, independent of the settings file.
///
/// Debug builds use a project-local development database, so `rune dev` never
/// touches the user's sessions. Release builds use the platform data directory.
/// An explicit `FOCUSTIME_DATA_HOME` takes precedence for isolated tests and
/// portable installations in either build.
pub fn user_path() -> Result<PathBuf, DatabaseError> {
    // Tests supply this override before starting a worker. Release builds only
    // use a test database when the caller explicitly requests that override.
    if let Some(base) = env::var_os("FOCUSTIME_DATA_HOME") {
        return Ok(PathBuf::from(base)
            .join("focustime")
            .join("sessions.sqlite3"));
    }
    #[cfg(debug_assertions)]
    {
        Ok(PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join(".focustime-dev")
            .join("sessions.sqlite3"))
    }
    #[cfg(not(debug_assertions))]
    {
        production_path()
    }
}

/// Returns the normal user database path, without development or test overrides.
///
/// This is only selected automatically by release builds.
///
/// # Errors
/// Returns an error when no platform data directory can be located.
#[cfg(not(debug_assertions))]
fn production_path() -> Result<PathBuf, DatabaseError> {
    #[cfg(target_os = "windows")]
    let base = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .or_else(|| env::var_os("APPDATA").map(PathBuf::from))
        .or_else(|| {
            env::var_os("USERPROFILE").map(|home| PathBuf::from(home).join("AppData").join("Local"))
        });
    #[cfg(target_os = "macos")]
    let base = env::var_os("HOME").map(|home| {
        PathBuf::from(home)
            .join("Library")
            .join("Application Support")
    });
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    let base = env::var_os("XDG_DATA_HOME").map(PathBuf::from).or_else(|| {
        env::var_os("HOME").map(|home| PathBuf::from(home).join(".local").join("share"))
    });
    Ok(base
        .ok_or(DatabaseError::NoDataDirectory)?
        .join("focustime")
        .join("sessions.sqlite3"))
}

/// Owns one SQLite connection; the UI uses it only through the worker boundary.
pub struct Database {
    pub(crate) connection: Connection,
}

impl Database {
    /// Opens or creates a database file and applies known migrations atomically.
    ///
    /// # Errors
    /// Returns filesystem, SQLite, or unsupported-schema errors.
    pub fn open(path: &Path) -> Result<Self, DatabaseError> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let connection = Connection::open(path)?;
        connection.busy_timeout(Duration::from_secs(3))?;
        let mut database = Self { connection };
        database.migrate()?;
        Ok(database)
    }

    /// Opens the selected database for this build and environment.
    ///
    /// # Errors
    /// Returns filesystem, SQLite, or unsupported-schema errors.
    pub fn open_user() -> Result<Self, DatabaseError> {
        Self::open(&user_path()?)
    }

    fn migrate(&mut self) -> Result<(), DatabaseError> {
        let version: i64 = self
            .connection
            .pragma_query_value(None, "user_version", |row| row.get(0))?;
        match version {
            0 => {
                let transaction = self.connection.transaction()?;
                transaction
                    .execute_batch(include_str!("../../migrations/001_initial_schema.sql"))?;
                transaction.commit()?;
            }
            1 => {}
            newer => return Err(DatabaseError::NewerSchema(newer)),
        }
        Ok(())
    }
}
