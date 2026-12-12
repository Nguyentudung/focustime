//! Local calendar boundaries converted to UTC Unix seconds for SQL filters.

use chrono::{Datelike, Days, Local, NaiveDate, TimeZone};

/// Periods offered by the History date filter.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum DateRange {
    /// Current local calendar day.
    Today,
    /// Monday through the end of today.
    ThisWeek,
    /// First of the month through the end of today.
    ThisMonth,
    #[default]
    /// Every stored session.
    AllTime,
}

impl DateRange {
    /// Stable value used by the History Select.
    pub fn code(self) -> &'static str {
        match self {
            Self::Today => "today",
            Self::ThisWeek => "week",
            Self::ThisMonth => "month",
            Self::AllTime => "all",
        }
    }
    /// Parses a filter value, falling back to All Time.
    pub fn from_code(value: &str) -> Self {
        match value {
            "today" => Self::Today,
            "week" => Self::ThisWeek,
            "month" => Self::ThisMonth,
            _ => Self::AllTime,
        }
    }
    /// Fluent key for this filter's visible label.
    pub fn label_key(self) -> &'static str {
        match self {
            Self::Today => "history-today",
            Self::ThisWeek => "history-week",
            Self::ThisMonth => "history-month",
            Self::AllTime => "history-all",
        }
    }
}

/// Inclusive start and exclusive end in Unix seconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// Inclusive Unix start, or no lower bound.
    pub start: Option<i64>,
    /// Exclusive Unix end, or no upper bound.
    pub end: Option<i64>,
}

fn day_start(date: NaiveDate) -> i64 {
    // Midnight may be skipped or repeated by a local timezone transition.
    // Pick the earliest valid local minute belonging to this date.
    for minute in 0..1440 {
        let local = date
            .and_hms_opt(minute / 60, minute % 60, 0)
            .expect("valid clock minute");
        if let Some(value) = Local.from_local_datetime(&local).earliest() {
            return value.timestamp();
        }
    }
    // Entire skipped calendar dates are exceptionally rare; the next day's boundary is safe.
    let next = date.checked_add_days(Days::new(1)).expect("next date");
    Local
        .from_local_datetime(&next.and_hms_opt(0, 0, 0).expect("midnight"))
        .earliest()
        .expect("local day boundary")
        .timestamp()
}

/// Converts a History range to correct local calendar boundaries.
pub fn history_bounds(range: DateRange, today: NaiveDate) -> Bounds {
    if range == DateRange::AllTime {
        return Bounds {
            start: None,
            end: None,
        };
    }
    let first = match range {
        DateRange::Today => today,
        DateRange::ThisWeek => {
            today - chrono::Duration::days(today.weekday().num_days_from_monday() as i64)
        }
        DateRange::ThisMonth => today.with_day(1).expect("first of month"),
        DateRange::AllTime => unreachable!(),
    };
    Bounds {
        start: Some(day_start(first)),
        end: Some(day_start(
            today.checked_add_days(Days::new(1)).expect("tomorrow"),
        )),
    }
}

/// Returns seven start/end pairs ordered oldest to newest, including today.
pub fn last_seven_days(today: NaiveDate) -> Vec<(NaiveDate, i64, i64)> {
    (0..7)
        .rev()
        .map(|back| {
            let date = today - chrono::Duration::days(back);
            let next = date.checked_add_days(Days::new(1)).expect("next date");
            (date, day_start(date), day_start(next))
        })
        .collect()
}

/// Inclusive local January 1 and exclusive next January 1 as Unix seconds.
pub fn year_bounds(today: NaiveDate) -> (i64, i64) {
    let first = NaiveDate::from_ymd_opt(today.year(), 1, 1).expect("valid year start");
    let next = NaiveDate::from_ymd_opt(today.year() + 1, 1, 1).expect("valid next year");
    (day_start(first), day_start(next))
}

/// Current date in the user's local timezone.
pub fn local_today() -> NaiveDate {
    Local::now().date_naive()
}

/// Converts a Unix timestamp to local date and time, returning `None` if out of range.
pub fn local_datetime(timestamp: i64) -> Option<chrono::DateTime<Local>> {
    Local.timestamp_opt(timestamp, 0).single()
}
