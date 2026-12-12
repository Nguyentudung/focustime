use chrono::NaiveDate;
use focustime::database::{SessionStatus, connection::Database, date::DateRange, history};
use std::{fs, path::Path, process::Command};

fn launch(base: &Path, script: &str, at: &str) {
    let script_path = base.join("timer-script.json");
    fs::create_dir_all(base).unwrap();
    fs::write(&script_path, script).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_focustime"))
        .env("FOCUSTIME_DATA_HOME", base)
        .env("XDG_CONFIG_HOME", base)
        .env("XDG_DATA_HOME", base)
        .env("LOCALAPPDATA", base)
        .env("APPDATA", base)
        .args(["--script", script_path.to_str().unwrap(), "--at", at])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

fn recorded(base: &Path) -> Vec<focustime::database::Session> {
    let db = Database::open(&base.join("focustime/sessions.sqlite3")).unwrap();
    history::get_page(
        &db,
        DateRange::AllTime,
        NaiveDate::from_ymd_opt(2025, 1, 1).unwrap(),
        0,
    )
    .unwrap()
    .sessions
}

#[test]
fn timer_controls_persist_only_active_seconds_across_pause_and_reset() {
    let base = super::temp_database("app-interruption")
        .parent()
        .unwrap()
        .to_path_buf();
    launch(
        &base,
        r#"[
          {"t":0.1,"type":"tap","key":"Timer"},
          {"t":0.3,"type":"tap","key":"timer-start-pause"},
          {"t":5.3,"type":"tap","key":"timer-start-pause"},
          {"t":8.3,"type":"tap","key":"timer-start-pause"},
          {"t":12.3,"type":"tap","key":"timer-reset"}
        ]"#,
        "14",
    );
    let sessions = recorded(&base);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].active_seconds, 9);
    assert_eq!(sessions[0].status, SessionStatus::Interrupted);
    fs::remove_dir_all(base).unwrap();
}

#[test]
fn natural_completion_persists_one_completed_focus_session() {
    let base = super::temp_database("app-completion")
        .parent()
        .unwrap()
        .to_path_buf();
    let config = base.join("focustime/settings.conf");
    fs::create_dir_all(config.parent().unwrap()).unwrap();
    fs::write(config, "focus_minutes=1\n").unwrap();
    launch(
        &base,
        r#"[
          {"t":0.1,"type":"tap","key":"Timer"},
          {"t":0.3,"type":"tap","key":"timer-start-pause"}
        ]"#,
        "62",
    );
    let sessions = recorded(&base);
    assert_eq!(sessions.len(), 1);
    assert_eq!(sessions[0].planned_seconds, 60);
    assert_eq!(sessions[0].active_seconds, 60);
    assert_eq!(sessions[0].status, SessionStatus::Completed);
    fs::remove_dir_all(base).unwrap();
}
