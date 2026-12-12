use chrono::NaiveDate;
use focustime::database::{
    SessionMode, SessionStatus, SessionWrite,
    connection::Database,
    date::{DateRange, history_bounds, last_seven_days, local_datetime, year_bounds},
    history, overview,
};

fn write(
    db: &Database,
    key: &str,
    mode: SessionMode,
    active: u32,
    planned: u32,
    start: i64,
    status: SessionStatus,
) {
    let session = SessionWrite {
        key: key.to_owned(),
        mode,
        planned_seconds: planned,
        active_seconds: active,
        started_at: start,
        ended_at: start + active as i64,
        status,
    };
    history::insert(db, &session).unwrap();
    history::finish(db, &session).unwrap();
}

#[test]
fn empty_database_has_seven_zero_days_and_zero_summaries() {
    let db = Database::open(&super::temp_database("empty-overview")).unwrap();
    let today = NaiveDate::from_ymd_opt(2025, 5, 14).unwrap();
    let snapshot = overview::get(&db, today).unwrap();
    assert_eq!(snapshot.total_focus_seconds, 0);
    assert_eq!(snapshot.completed_focus_sessions, 0);
    assert_eq!(snapshot.average_completed_focus_seconds, 0);
    assert_eq!(snapshot.daily.len(), 7);
    assert!(snapshot.daily.iter().all(|day| day.seconds == 0));
}

#[test]
fn focus_metrics_exclude_breaks_and_completed_count_excludes_interruptions() {
    let db = Database::open(&super::temp_database("overview-modes")).unwrap();
    let today = NaiveDate::from_ymd_opt(2025, 5, 14).unwrap();
    let days = last_seven_days(today);
    write(
        &db,
        "focus-completed",
        SessionMode::Pomodoro,
        1500,
        1500,
        days[6].1 + 3600,
        SessionStatus::Completed,
    );
    write(
        &db,
        "focus-interrupted",
        SessionMode::Pomodoro,
        300,
        1500,
        days[6].1 + 7200,
        SessionStatus::Interrupted,
    );
    write(
        &db,
        "short",
        SessionMode::ShortBreak,
        180,
        300,
        days[5].1 + 3600,
        SessionStatus::Interrupted,
    );
    write(
        &db,
        "long",
        SessionMode::LongBreak,
        900,
        900,
        days[4].1 + 3600,
        SessionStatus::Completed,
    );
    write(
        &db,
        "old",
        SessionMode::Pomodoro,
        1500,
        1500,
        days[0].1 - 3600,
        SessionStatus::Completed,
    );
    let snapshot = overview::get(&db, today).unwrap();
    assert_eq!(snapshot.total_focus_seconds, 1800);
    assert_eq!(snapshot.completed_focus_sessions, 1);
    assert_eq!(snapshot.average_completed_focus_seconds, 1500);
    assert_eq!(snapshot.daily[6].seconds, 1800);
    assert_eq!(snapshot.daily[5].seconds, 0);
    assert_eq!(snapshot.distribution.pomodoro, 1800);
    assert_eq!(snapshot.distribution.short_break, 180);
    assert_eq!(snapshot.distribution.long_break, 900);
}

#[test]
fn yearly_contributions_aggregate_local_days_and_exclude_breaks_and_other_years() {
    let db = Database::open(&super::temp_database("yearly-contributions")).unwrap();
    let today = NaiveDate::from_ymd_opt(2024, 12, 31).unwrap();
    let leap_day = NaiveDate::from_ymd_opt(2024, 2, 29).unwrap();
    let leap_start = history_bounds(DateRange::Today, leap_day).start.unwrap();
    write(
        &db,
        "completed",
        SessionMode::Pomodoro,
        1500,
        1500,
        leap_start + 3600,
        SessionStatus::Completed,
    );
    write(
        &db,
        "interrupted",
        SessionMode::Pomodoro,
        300,
        1500,
        leap_start + 7200,
        SessionStatus::Interrupted,
    );
    write(
        &db,
        "break",
        SessionMode::ShortBreak,
        300,
        300,
        leap_start + 10800,
        SessionStatus::Completed,
    );
    let (year_start, year_end) = year_bounds(today);
    assert_eq!(
        local_datetime(year_start).unwrap().date_naive(),
        NaiveDate::from_ymd_opt(2024, 1, 1).unwrap()
    );
    assert_eq!(
        local_datetime(year_end).unwrap().date_naive(),
        NaiveDate::from_ymd_opt(2025, 1, 1).unwrap()
    );
    write(
        &db,
        "previous",
        SessionMode::Pomodoro,
        1500,
        1500,
        year_start - 1800,
        SessionStatus::Completed,
    );
    write(
        &db,
        "next",
        SessionMode::Pomodoro,
        1500,
        1500,
        year_end + 3600,
        SessionStatus::Completed,
    );
    let snapshot = overview::get(&db, today).unwrap();
    assert_eq!(snapshot.year, 2024);
    assert_eq!(snapshot.contributions.len(), 1);
    assert_eq!(snapshot.contributions[0].date, leap_day);
    assert_eq!(snapshot.contributions[0].seconds, 1800);
    assert_eq!(snapshot.contributions[0].completed_sessions, 1);
}
