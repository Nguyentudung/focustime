//! Database path choice for the development UI workflow.

#[cfg(debug_assertions)]
#[test]
fn debug_build_uses_project_local_database_without_an_explicit_override() {
    if std::env::var_os("FOCUSTIME_DATA_HOME").is_some() {
        return;
    }
    let selected = focustime::database::connection::user_path().unwrap();
    let expected =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(".focustime-dev/sessions.sqlite3");
    assert_eq!(selected, expected);
}
