use std::{fs, process::Command};

#[test]
fn overview_and_timer_keep_their_content_separate() {
    let dir = std::env::temp_dir().join(format!("focustime-pages-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let dashboard = dir.join("dashboard.json");
    let timer = dir.join("timer.json");
    let script = dir.join("timer-script.json");
    fs::write(&script, r#"[{"t":0.1,"type":"tap","key":"Timer"}]"#).unwrap();
    let app = env!("CARGO_BIN_EXE_focustime");

    let output = Command::new(app)
        .env("XDG_CONFIG_HOME", &dir)
        .env("XDG_DATA_HOME", &dir)
        .env("FOCUSTIME_DATA_HOME", &dir)
        .env("LOCALAPPDATA", &dir)
        .env("APPDATA", &dir)
        .args(["--tree", dashboard.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let dashboard_tree = fs::read_to_string(&dashboard).unwrap();
    assert!(dashboard_tree.contains("\"key\": \"overview-page\""));
    assert!(!dashboard_tree.contains("\"key\": \"timer-page\""));
    assert!(!dashboard_tree.contains("\"text\": \"25:00\""));
    assert!(!dashboard_tree.contains("\"text\": \"Start\""));
    assert!(!dashboard_tree.contains("\"text\": \"Reset\""));

    let output = Command::new(app)
        .env("XDG_CONFIG_HOME", &dir)
        .env("XDG_DATA_HOME", &dir)
        .env("FOCUSTIME_DATA_HOME", &dir)
        .env("LOCALAPPDATA", &dir)
        .env("APPDATA", &dir)
        .args([
            "--script",
            script.to_str().unwrap(),
            "--at",
            "1",
            "--tree",
            timer.to_str().unwrap(),
        ])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let timer_tree = fs::read_to_string(&timer).unwrap();
    assert!(timer_tree.contains("\"key\": \"timer-page\""));
    assert!(timer_tree.contains("\"text\": \"25:00\""));
    assert!(timer_tree.contains("\"text\": \"Start\""));
    assert!(timer_tree.contains("\"text\": \"Reset\""));
    fs::remove_dir_all(dir).unwrap();
}
