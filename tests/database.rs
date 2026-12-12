//! SQLite and session lifecycle integration coverage using isolated temporary files.

#[path = "database/app_integration.rs"]
mod app_integration;
#[path = "database/history.rs"]
mod history;
#[path = "database/overview.rs"]
mod overview;
#[path = "database/session_tracking.rs"]
mod session_tracking;

fn temp_database(name: &str) -> std::path::PathBuf {
    let nonce = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    std::env::temp_dir()
        .join(format!("focustime-{name}-{}-{nonce}", std::process::id()))
        .join("sessions.sqlite3")
}
