//! Seven-day FocusTime statistics from prepared SQL queries.

use super::{
    DatabaseError, SessionMode,
    connection::Database,
    date::{last_seven_days, year_bounds},
};
use chrono::{Datelike, NaiveDate};
use rusqlite::params;

/// Focus time for one local calendar date.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DailyFocus {
    /// Local calendar date.
    pub date: NaiveDate,
    /// Active Pomodoro seconds attributed to sessions started on this date.
    pub seconds: u64,
}

/// Recorded focus activity for one local date in the current-year calendar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContributionDay {
    /// Local date derived from the session start timestamp.
    pub date: NaiveDate,
    /// Active Pomodoro seconds, including interrupted sessions.
    pub seconds: u64,
    /// Naturally completed Pomodoro sessions only.
    pub completed_sessions: u64,
}

/// Tracked time split by timer mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ModeDistribution {
    /// Active Pomodoro seconds, completed or interrupted.
    pub pomodoro: u64,
    /// Active short-break seconds.
    pub short_break: u64,
    /// Active long-break seconds.
    pub long_break: u64,
}

/// Dashboard data for seven local calendar days, including today.
#[derive(Clone, Debug)]
pub struct Overview {
    /// Local calendar year represented by the contribution graph.
    pub year: i32,
    /// Active Pomodoro time in the seven-day window.
    pub total_focus_seconds: u64,
    /// Completed Pomodoro sessions only.
    pub completed_focus_sessions: u64,
    /// Mean active duration of completed Pomodoro sessions.
    pub average_completed_focus_seconds: u64,
    /// Seven local dates, including zero-activity days.
    pub daily: Vec<DailyFocus>,
    /// Tracked active seconds by mode.
    pub distribution: ModeDistribution,
    /// Nonzero dates in the year; the UI fills dates without records.
    pub contributions: Vec<ContributionDay>,
}

fn positive(value: i64, field: &'static str) -> Result<u64, DatabaseError> {
    u64::try_from(value).map_err(|_| DatabaseError::InvalidData(field))
}

/// Queries all dashboard metrics using local day boundaries and zero-filled days.
///
/// # Errors
/// Returns SQL errors or invalid stored aggregate values.
pub fn get(db: &Database, today: NaiveDate) -> Result<Overview, DatabaseError> {
    let days = last_seven_days(today);
    let start = days.first().expect("seven days").1;
    let end = days.last().expect("seven days").2;
    let total: i64 = db
        .connection
        .prepare_cached(include_str!(
            "../../queries/overview/get_total_focus_time.sql"
        ))?
        .query_row(params![start, end], |row| row.get(0))?;
    let completed: i64 = db
        .connection
        .prepare_cached(include_str!(
            "../../queries/overview/get_completed_sessions.sql"
        ))?
        .query_row(params![start, end], |row| row.get(0))?;
    let average: i64 = db
        .connection
        .prepare_cached(include_str!(
            "../../queries/overview/get_average_focus_time.sql"
        ))?
        .query_row(params![start, end], |row| row.get(0))?;
    let mut daily_query = db.connection.prepare_cached(include_str!(
        "../../queries/overview/get_daily_focus_activity.sql"
    ))?;
    let mut daily = Vec::with_capacity(7);
    for (date, first, next) in days {
        let seconds: i64 = daily_query.query_row(params![first, next], |row| row.get(0))?;
        daily.push(DailyFocus {
            date,
            seconds: positive(seconds, "daily focus")?,
        });
    }
    let mut distribution = ModeDistribution::default();
    let mut query = db.connection.prepare_cached(include_str!(
        "../../queries/overview/get_mode_distribution.sql"
    ))?;
    let rows = query.query_map(params![start, end], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
    })?;
    for row in rows {
        let (mode, seconds) = row?;
        let seconds = positive(seconds, "mode duration")?;
        match SessionMode::from_db(&mode)? {
            SessionMode::Pomodoro => distribution.pomodoro = seconds,
            SessionMode::ShortBreak => distribution.short_break = seconds,
            SessionMode::LongBreak => distribution.long_break = seconds,
        }
    }
    let (year_start, year_end) = year_bounds(today);
    let mut contribution_query = db.connection.prepare_cached(include_str!(
        "../../queries/overview/get_yearly_contributions.sql"
    ))?;
    let contributions = contribution_query
        .query_map(params![year_start, year_end], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
            ))
        })?
        .map(|row| {
            let (date, seconds, completed_sessions) = row?;
            let date = NaiveDate::parse_from_str(&date, "%Y-%m-%d")
                .map_err(|_| DatabaseError::InvalidData("contribution date"))?;
            Ok(ContributionDay {
                date,
                seconds: positive(seconds, "contribution duration")?,
                completed_sessions: positive(completed_sessions, "contribution count")?,
            })
        })
        .collect::<Result<Vec<_>, DatabaseError>>()?;
    Ok(Overview {
        year: today.year(),
        total_focus_seconds: positive(total, "total focus")?,
        completed_focus_sessions: positive(completed, "completed count")?,
        average_completed_focus_seconds: positive(average, "average focus")?,
        daily,
        distribution,
        contributions,
    })
}
