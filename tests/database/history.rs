use chrono::NaiveDate;
use focustime::database::{
    SessionMode, SessionStatus, SessionWrite,
    connection::Database,
    date::{DateRange, history_bounds},
    history,
};

fn record(
    key: &str,
    mode: SessionMode,
    planned: u32,
    active: u32,
    at: i64,
    status: SessionStatus,
) -> SessionWrite {
    SessionWrite {
        key: key.to_owned(),
        mode,
        planned_seconds: planned,
        active_seconds: active,
        started_at: at,
        ended_at: at + 90,
        status,
    }
}

#[test]
fn initialization_migrates_once_and_rejects_newer_schema() {
    let path = super::temp_database("migration");
    let db = Database::open(&path).unwrap();
    let connection = rusqlite::Connection::open(&path).unwrap();
    let version: i64 = connection
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .unwrap();
    assert_eq!(version, 1);
    drop(db);
    let db = Database::open(&path).unwrap();
    connection.pragma_update(None, "user_version", 2).unwrap();
    drop(db);
    assert!(matches!(
        Database::open(&path),
        Err(focustime::database::DatabaseError::NewerSchema(2))
    ));
}

#[test]
fn initialization_reports_unwritable_parent_without_touching_user_data() {
    let parent = super::temp_database("open-error");
    std::fs::create_dir_all(parent.parent().unwrap()).unwrap();
    std::fs::write(&parent, b"parent is a regular file").unwrap();
    let result = Database::open(&parent.join("sessions.sqlite3"));
    assert!(matches!(
        result,
        Err(focustime::database::DatabaseError::Io(_))
    ));
}

#[test]
fn insertion_checkpoint_and_finalization_are_idempotent() {
    let db = Database::open(&super::temp_database("lifecycle")).unwrap();
    let initial = record(
        "session-a",
        SessionMode::Pomodoro,
        1500,
        0,
        1_700_000_000,
        SessionStatus::Interrupted,
    );
    assert!(history::insert(&db, &initial).unwrap());
    assert!(!history::insert(&db, &initial).unwrap());
    let checkpoint = SessionWrite {
        active_seconds: 120,
        ..initial.clone()
    };
    assert!(history::checkpoint(&db, &checkpoint).unwrap());
    let finish = SessionWrite {
        active_seconds: 1500,
        status: SessionStatus::Completed,
        ..initial.clone()
    };
    assert!(history::finish(&db, &finish).unwrap());
    assert!(!history::finish(&db, &finish).unwrap());
    assert!(!history::checkpoint(&db, &checkpoint).unwrap());
    let page = history::get_page(
        &db,
        DateRange::AllTime,
        NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        0,
    )
    .unwrap();
    assert_eq!(page.sessions.len(), 1);
    assert_eq!(page.sessions[0].active_seconds, 1500);
    assert_eq!(page.sessions[0].status, SessionStatus::Completed);
    assert_eq!(
        history::get_by_id(&db, page.sessions[0].id).unwrap(),
        Some(page.sessions[0].clone())
    );
    assert!(history::get_by_id(&db, -1).unwrap().is_none());
}

#[test]
fn calendar_filters_and_summary_exclude_incomplete_zero_time_records() {
    let db = Database::open(&super::temp_database("filters")).unwrap();
    let today = NaiveDate::from_ymd_opt(2025, 5, 14).unwrap();
    let today_start = history_bounds(DateRange::Today, today).start.unwrap();
    let week_start = history_bounds(DateRange::ThisWeek, today).start.unwrap();
    let month_start = history_bounds(DateRange::ThisMonth, today).start.unwrap();
    let data = [
        record(
            "today-focus",
            SessionMode::Pomodoro,
            1500,
            1500,
            today_start + 3600,
            SessionStatus::Completed,
        ),
        record(
            "week-break",
            SessionMode::ShortBreak,
            300,
            180,
            week_start + 3600,
            SessionStatus::Interrupted,
        ),
        record(
            "month-focus",
            SessionMode::Pomodoro,
            1500,
            600,
            month_start + 3600,
            SessionStatus::Interrupted,
        ),
        record(
            "older",
            SessionMode::LongBreak,
            900,
            900,
            month_start - 86_400,
            SessionStatus::Completed,
        ),
        record(
            "zero",
            SessionMode::Pomodoro,
            1500,
            0,
            today_start + 7200,
            SessionStatus::Interrupted,
        ),
    ];
    for entry in data {
        history::insert(&db, &entry).unwrap();
        if entry.active_seconds > 0 {
            history::finish(&db, &entry).unwrap();
        }
    }
    let page = |range| history::get_page(&db, range, today, 0).unwrap();
    assert_eq!(page(DateRange::Today).sessions.len(), 1);
    assert_eq!(page(DateRange::ThisWeek).sessions.len(), 2);
    assert_eq!(page(DateRange::ThisMonth).sessions.len(), 3);
    assert_eq!(page(DateRange::AllTime).sessions.len(), 4);
    assert_eq!(page(DateRange::AllTime).total_tracked_seconds, 3180);
    assert_eq!(page(DateRange::AllTime).completed_focus_sessions, 1);
}

#[test]
fn invalid_session_duration_is_rejected_before_sql() {
    let db = Database::open(&super::temp_database("invalid")).unwrap();
    let bad = record(
        "bad",
        SessionMode::Pomodoro,
        30,
        31,
        1_700_000_000,
        SessionStatus::Interrupted,
    );
    assert!(history::insert(&db, &bad).is_err());
    assert!(
        history::get_page(
            &db,
            DateRange::AllTime,
            NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            0
        )
        .unwrap()
        .sessions
        .is_empty()
    );
}

#[test]
fn empty_initial_rows_are_discarded_and_pruned_after_a_crash() {
    let path = super::temp_database("empty-cleanup");
    let db = Database::open(&path).unwrap();
    let first = record(
        "discard-now",
        SessionMode::Pomodoro,
        1500,
        0,
        1_700_000_000,
        SessionStatus::Interrupted,
    );
    let second = SessionWrite {
        key: "crashed-before-checkpoint".to_owned(),
        ..first.clone()
    };
    history::insert(&db, &first).unwrap();
    history::insert(&db, &second).unwrap();
    assert!(history::discard(&db, &first.key).unwrap());
    assert!(!history::discard(&db, &first.key).unwrap());
    assert_eq!(history::prune_empty(&db).unwrap(), 1);
    assert_eq!(history::prune_empty(&db).unwrap(), 0);
    assert!(
        history::get_page(
            &db,
            DateRange::AllTime,
            NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
            0
        )
        .unwrap()
        .sessions
        .is_empty()
    );
}

#[test]
fn history_pages_one_hundred_sessions_without_losing_order() {
    let db = Database::open(&super::temp_database("pagination")).unwrap();
    for index in 0..205 {
        let entry = record(
            &format!("page-{index}"),
            SessionMode::Pomodoro,
            1500,
            60,
            1_700_000_000 + index * 100,
            SessionStatus::Interrupted,
        );
        history::insert(&db, &entry).unwrap();
        history::finish(&db, &entry).unwrap();
    }
    let today = NaiveDate::from_ymd_opt(2025, 1, 1).unwrap();
    let first = history::get_page(&db, DateRange::AllTime, today, 0).unwrap();
    let second = history::get_page(&db, DateRange::AllTime, today, 100).unwrap();
    let third = history::get_page(&db, DateRange::AllTime, today, 200).unwrap();
    assert_eq!(
        (
            first.sessions.len(),
            second.sessions.len(),
            third.sessions.len()
        ),
        (100, 100, 5)
    );
    assert!(first.has_more && second.has_more);
    assert!(!third.has_more);
    assert!(first.sessions.last().unwrap().started_at > second.sessions[0].started_at);
    assert!(second.sessions.last().unwrap().started_at > third.sessions[0].started_at);
    assert_eq!(third.total_tracked_seconds, 205 * 60);
}
