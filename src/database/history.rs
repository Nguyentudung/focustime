//! Parameterized session writes and paged History reads.

use super::{
    DatabaseError, Session, SessionMode, SessionStatus, SessionWrite,
    connection::Database,
    date::{Bounds, DateRange, history_bounds},
};
use chrono::NaiveDate;
use rusqlite::{OptionalExtension, params};

/// Number of visible sessions fetched for each History page.
pub const PAGE_SIZE: usize = 100;

/// A page of History entries and its range-wide summary.
#[derive(Clone, Debug)]
pub struct HistoryPage {
    /// Selected filter.
    pub range: DateRange,
    /// Latest sessions, newest first.
    pub sessions: Vec<Session>,
    /// Seconds tracked in all modes for this period.
    pub total_tracked_seconds: u64,
    /// Completed Pomodoro sessions for this period.
    pub completed_focus_sessions: u64,
    /// Whether another page can be loaded.
    pub has_more: bool,
}

fn valid(write: &SessionWrite) -> Result<(), DatabaseError> {
    if write.planned_seconds == 0
        || write.active_seconds > write.planned_seconds
        || (write.status == SessionStatus::Completed
            && write.active_seconds != write.planned_seconds)
        || write.ended_at < write.started_at
    {
        return Err(DatabaseError::InvalidData("session write"));
    }
    Ok(())
}

/// Inserts an interrupted initial row; repeated keys are ignored.
///
/// # Errors
/// Returns invalid-input and SQLite errors.
pub fn insert(db: &Database, write: &SessionWrite) -> Result<bool, DatabaseError> {
    valid(write)?;
    let mut statement = db
        .connection
        .prepare_cached(include_str!("../../queries/history/insert_session.sql"))?;
    Ok(statement.execute(params![
        write.key,
        write.mode.as_db(),
        write.planned_seconds,
        write.started_at
    ])? > 0)
}

/// Saves active time while leaving a session interrupted until natural completion.
///
/// # Errors
/// Returns invalid-input and SQLite errors.
pub fn checkpoint(db: &Database, write: &SessionWrite) -> Result<bool, DatabaseError> {
    valid(write)?;
    let mut statement = db
        .connection
        .prepare_cached(include_str!("../../queries/history/checkpoint_session.sql"))?;
    Ok(statement.execute(params![write.key, write.active_seconds, write.ended_at])? > 0)
}

/// Finalizes a session once; later duplicate finalization has no effect.
///
/// # Errors
/// Returns invalid-input and SQLite errors.
pub fn finish(db: &Database, write: &SessionWrite) -> Result<bool, DatabaseError> {
    valid(write)?;
    let mut statement = db
        .connection
        .prepare_cached(include_str!("../../queries/history/finish_session.sql"))?;
    Ok(statement.execute(params![
        write.key,
        write.active_seconds,
        write.ended_at,
        write.status.as_db()
    ])? > 0)
}

/// Removes a started session that accumulated no active time.
///
/// # Errors
/// Returns a SQLite error if the delete cannot be completed.
pub fn discard(db: &Database, key: &str) -> Result<bool, DatabaseError> {
    let mut statement = db
        .connection
        .prepare_cached(include_str!("../../queries/history/delete_session.sql"))?;
    Ok(statement.execute(params![key])? > 0)
}

/// Prunes empty initial rows left by abrupt process termination.
///
/// # Errors
/// Returns a SQLite error if cleanup cannot be completed.
pub fn prune_empty(db: &Database) -> Result<usize, DatabaseError> {
    let mut statement = db.connection.prepare_cached(include_str!(
        "../../queries/history/prune_empty_sessions.sql"
    ))?;
    Ok(statement.execute([])?)
}

fn session_from_row(
    row: &rusqlite::Row<'_>,
) -> rusqlite::Result<(i64, String, i64, i64, i64, i64, String)> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
    ))
}

fn decode(raw: (i64, String, i64, i64, i64, i64, String)) -> Result<Session, DatabaseError> {
    let (id, mode, planned, active, started_at, ended_at, status) = raw;
    let planned_seconds =
        u32::try_from(planned).map_err(|_| DatabaseError::InvalidData("planned duration"))?;
    let active_seconds =
        u32::try_from(active).map_err(|_| DatabaseError::InvalidData("active duration"))?;
    let status = SessionStatus::from_db(&status)?;
    if planned_seconds == 0
        || active_seconds > planned_seconds
        || (status == SessionStatus::Completed && active_seconds != planned_seconds)
        || ended_at < started_at
    {
        return Err(DatabaseError::InvalidData("session"));
    }
    Ok(Session {
        id,
        mode: SessionMode::from_db(&mode)?,
        planned_seconds,
        active_seconds,
        started_at,
        ended_at,
        status,
    })
}

/// Looks up one session by its SQLite ID.
///
/// # Errors
/// Returns SQL errors or invalid stored data.
pub fn get_by_id(db: &Database, id: i64) -> Result<Option<Session>, DatabaseError> {
    let mut statement = db
        .connection
        .prepare_cached(include_str!("../../queries/history/get_session_by_id.sql"))?;
    statement
        .query_row(params![id], session_from_row)
        .optional()?
        .map(decode)
        .transpose()
}

/// Reads up to one page plus a lookahead row for pagination.
///
/// # Errors
/// Returns SQL errors or invalid stored data.
pub fn get_page(
    db: &Database,
    range: DateRange,
    today: NaiveDate,
    offset: usize,
) -> Result<HistoryPage, DatabaseError> {
    let Bounds { start, end } = history_bounds(range, today);
    let mut statement = db
        .connection
        .prepare_cached(include_str!("../../queries/history/get_sessions.sql"))?;
    let rows = statement.query_map(
        params![start, end, (PAGE_SIZE + 1) as i64, offset as i64],
        session_from_row,
    )?;
    let mut sessions = Vec::with_capacity(PAGE_SIZE + 1);
    for row in rows {
        sessions.push(decode(row?)?);
    }
    let has_more = sessions.len() > PAGE_SIZE;
    sessions.truncate(PAGE_SIZE);
    let mut summary = db.connection.prepare_cached(include_str!(
        "../../queries/history/get_history_summary.sql"
    ))?;
    let (total, completed): (i64, i64) =
        summary.query_row(params![start, end], |row| Ok((row.get(0)?, row.get(1)?)))?;
    Ok(HistoryPage {
        range,
        sessions,
        total_tracked_seconds: u64::try_from(total)
            .map_err(|_| DatabaseError::InvalidData("tracked time"))?,
        completed_focus_sessions: u64::try_from(completed)
            .map_err(|_| DatabaseError::InvalidData("completed count"))?,
        has_more,
    })
}
