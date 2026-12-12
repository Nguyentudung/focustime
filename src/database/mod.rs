//! SQLite storage, calendar ranges, and read models for tracked sessions.

pub mod connection;
pub mod date;
pub mod history;
pub mod overview;
pub mod worker;

use std::{error::Error, fmt};

/// Storage and data-validation failures surfaced to the application boundary.
#[derive(Debug)]
pub enum DatabaseError {
    /// The filesystem could not prepare the application data directory.
    Io(std::io::Error),
    /// SQLite could not open, migrate, read, or write the database.
    Sqlite(rusqlite::Error),
    /// A stored value does not belong to the current schema's domain.
    InvalidData(&'static str),
    /// A newer application has already migrated this database.
    NewerSchema(i64),
    /// No application data directory can be found.
    NoDataDirectory,
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(f, "database filesystem error: {error}"),
            Self::Sqlite(error) => write!(f, "database error: {error}"),
            Self::InvalidData(field) => write!(f, "invalid stored {field}"),
            Self::NewerSchema(version) => write!(f, "unsupported database schema {version}"),
            Self::NoDataDirectory => write!(f, "application data directory unavailable"),
        }
    }
}

impl Error for DatabaseError {}

impl From<std::io::Error> for DatabaseError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<rusqlite::Error> for DatabaseError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Sqlite(value)
    }
}

/// One of the three tracked countdown modes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionMode {
    /// Focus countdown.
    Pomodoro,
    /// Short break countdown.
    ShortBreak,
    /// Long break countdown.
    LongBreak,
}

impl SessionMode {
    /// Stable value stored in SQLite.
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Pomodoro => "pomodoro",
            Self::ShortBreak => "short_break",
            Self::LongBreak => "long_break",
        }
    }
    /// Parses a stored mode, rejecting unexpected values.
    pub fn from_db(value: &str) -> Result<Self, DatabaseError> {
        match value {
            "pomodoro" => Ok(Self::Pomodoro),
            "short_break" => Ok(Self::ShortBreak),
            "long_break" => Ok(Self::LongBreak),
            _ => Err(DatabaseError::InvalidData("mode")),
        }
    }
}

impl From<crate::timer::TimerMode> for SessionMode {
    fn from(value: crate::timer::TimerMode) -> Self {
        match value {
            crate::timer::TimerMode::Pomodoro => Self::Pomodoro,
            crate::timer::TimerMode::ShortBreak => Self::ShortBreak,
            crate::timer::TimerMode::LongBreak => Self::LongBreak,
        }
    }
}

/// Durable outcome of a tracked countdown.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SessionStatus {
    /// Countdown naturally reached zero.
    Completed,
    /// Countdown was reset, changed, closed, or left active after abrupt exit.
    Interrupted,
}

impl SessionStatus {
    /// Stable value stored in SQLite.
    pub fn as_db(self) -> &'static str {
        match self {
            Self::Completed => "completed",
            Self::Interrupted => "interrupted",
        }
    }
    /// Parses a stored outcome, rejecting unexpected values.
    pub fn from_db(value: &str) -> Result<Self, DatabaseError> {
        match value {
            "completed" => Ok(Self::Completed),
            "interrupted" => Ok(Self::Interrupted),
            _ => Err(DatabaseError::InvalidData("status")),
        }
    }
}

/// Validated persistent session as used by History and Overview.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    /// SQLite primary key.
    pub id: i64,
    /// Countdown mode at start.
    pub mode: SessionMode,
    /// Intended countdown length, in seconds.
    pub planned_seconds: u32,
    /// Counted active time, excluding pauses.
    pub active_seconds: u32,
    /// Unix seconds when Start was first pressed.
    pub started_at: i64,
    /// Unix seconds of the latest checkpoint or final transition.
    pub ended_at: i64,
    /// Completion or interruption.
    pub status: SessionStatus,
}

/// Data sent from the timer integration layer to SQLite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SessionWrite {
    /// Unique, process-generated key used to make writes idempotent.
    pub key: String,
    /// Countdown mode.
    pub mode: SessionMode,
    /// Planned duration in seconds.
    pub planned_seconds: u32,
    /// Actual active duration in seconds.
    pub active_seconds: u32,
    /// Start time as Unix seconds.
    pub started_at: i64,
    /// Latest checkpoint or final time as Unix seconds.
    pub ended_at: i64,
    /// Current durable outcome.
    pub status: SessionStatus,
}
