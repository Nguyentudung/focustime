//! Rune headless interaction coverage for component composition and data pages.

use focustime::{
    database::{connection::Database, date::local_today, history, overview},
    localization,
    settings::{Appearance, Locale, Settings},
};
use std::{fs, path::PathBuf, process::Command, time::SystemTime};

struct IsolatedApp {
    root: PathBuf,
}

impl IsolatedApp {
    fn new(name: &str) -> Self {
        let nonce = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("focustime-ui-{name}-{nonce}"));
        fs::create_dir_all(&root).unwrap();
        Self { root }
    }

    fn generate(&self, preset: &str) {
        let output = Command::new("python3")
            .env_remove("FOCUSTIME_DATA_HOME")
            .args([
                concat!(env!("CARGO_MANIFEST_DIR"), "/scripts/generate_test_data.py"),
                "--preset",
                preset,
                "--seed",
                "23",
                "--database",
                self.database().to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }

    fn database(&self) -> PathBuf {
        self.root.join("focustime/sessions.sqlite3")
    }

    fn render(&self, script: &str, at: &str, size: &str) -> String {
        let script_file = self.root.join("script.json");
        let tree = self.root.join("tree.json");
        fs::write(&script_file, script).unwrap();
        let output = Command::new(env!("CARGO_BIN_EXE_focustime"))
            .env("XDG_CONFIG_HOME", &self.root)
            .env("XDG_DATA_HOME", &self.root)
            .env("FOCUSTIME_DATA_HOME", &self.root)
            .env("LOCALAPPDATA", &self.root)
            .env("APPDATA", &self.root)
            .args([
                "--size",
                size,
                "--script",
                script_file.to_str().unwrap(),
                "--at",
                at,
                "--tree",
                tree.to_str().unwrap(),
            ])
            .output()
            .unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        fs::read_to_string(tree).unwrap()
    }
}

impl Drop for IsolatedApp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

#[test]
fn timer_buttons_and_segmented_modes_update_the_rendered_countdown() {
    let app = IsolatedApp::new("timer-controls");
    for (segment, expected) in [("segment1", "05:00"), ("segment2", "15:00")] {
        let script = format!(
            r#"[{{"t":0.1,"type":"tap","key":"Timer"}},{{"t":0.3,"type":"tap","key":"{segment}"}}]"#
        );
        let tree = app.render(&script, "1", "600x500");
        assert!(tree.contains(&format!("\"text\": \"{expected}\"")));
        assert!(tree.contains("\"key\": \"timer-start-pause\""));
        assert!(tree.contains("\"key\": \"timer-reset\""));
    }
    let running = app.render(
        r#"[{"t":0.1,"type":"tap","key":"Timer"},{"t":0.3,"type":"tap","key":"timer-start-pause"}]"#,
        "2.3",
        "1080x660",
    );
    assert!(running.contains("\"text\": \"24:"));
    assert!(running.contains("\"label\": \"Pause\""));
    let paused = app.render(
        r#"[{"t":0.1,"type":"tap","key":"Timer"},{"t":0.3,"type":"tap","key":"timer-start-pause"},{"t":2.3,"type":"tap","key":"timer-start-pause"}]"#,
        "5",
        "1080x660",
    );
    let paused_time = paused
        .split("\"text\": \"24:")
        .nth(1)
        .expect("paused countdown")
        .chars()
        .take(2)
        .collect::<String>();
    assert!(paused.contains("\"label\": \"Start\""));
    let still_paused = app.render(
        r#"[{"t":0.1,"type":"tap","key":"Timer"},{"t":0.3,"type":"tap","key":"timer-start-pause"},{"t":2.3,"type":"tap","key":"timer-start-pause"}]"#,
        "10",
        "1080x660",
    );
    assert!(still_paused.contains(&format!("\"text\": \"24:{paused_time}\"")));
    let reset = app.render(
        r#"[{"t":0.1,"type":"tap","key":"Timer"},{"t":0.3,"type":"tap","key":"timer-start-pause"},{"t":2.3,"type":"tap","key":"timer-reset"}]"#,
        "3",
        "1080x660",
    );
    assert!(reset.contains("\"text\": \"25:00\""));
}

#[test]
fn generated_data_drives_overview_and_history_text() {
    let app = IsolatedApp::new("data-pages");
    app.generate("weekly");
    let db = Database::open(&app.database()).unwrap();
    let today = local_today();
    let metrics = overview::get(&db, today).unwrap();
    let page =
        history::get_page(&db, focustime::database::date::DateRange::AllTime, today, 0).unwrap();
    assert_eq!(metrics.daily.len(), 7);
    assert!(metrics.daily.iter().any(|day| day.seconds == 0));
    assert!(page.sessions.len() > 1);
    let overview_tree = app.render("[]", "1.5", "1080x660");
    assert!(overview_tree.contains(&format!(
        "\"text\": \"{}\"",
        localization::format_duration(Locale::English, metrics.total_focus_seconds)
    )));
    assert!(overview_tree.contains(&format!(
        "\"text\": \"{}\"",
        metrics.completed_focus_sessions
    )));
    assert!(overview_tree.contains("\"text\": \"Daily focus activity\""));
    assert!(overview_tree.contains("\"text\": \"Focus activity\""));
    assert!(overview_tree.contains("\"key\": \"contribution-scroll\""));
    assert!(overview_tree.contains("\"key\": \"contribution-"));
    let latest = metrics.contributions.last().unwrap();
    assert!(overview_tree.contains(&format!("contribution-{}", latest.date)));
    assert!(overview_tree.contains("completed sessions"));
    assert!(overview_tree.contains("\"text\": \"00:00\""));
    let history_tree = app.render(
        r#"[{"t":0.1,"type":"tap","key":"History"}]"#,
        "1.5",
        "1080x660",
    );
    let first_date = focustime::database::date::local_datetime(page.sessions[0].started_at)
        .unwrap()
        .format("%d/%m/%Y")
        .to_string();
    assert!(history_tree.contains(&format!("\"text\": \"{first_date}\"")));
    assert!(history_tree.contains("\"text\": \"Completed\""));
    assert!(history_tree.contains("\"text\": \"Interrupted\""));
    assert!(history_tree.contains("Active "));
    assert!(history_tree.contains("Planned "));
    assert!(history_tree.contains(&format!(
        "\"text\": \"{}\"",
        localization::format_duration(Locale::English, page.total_tracked_seconds)
    )));
}

#[test]
fn empty_data_pages_show_zero_metrics_and_explanatory_states() {
    let app = IsolatedApp::new("empty-data");
    app.generate("empty");
    let overview = app.render("[]", "1.5", "600x500");
    assert!(overview.contains("\"text\": \"No sessions recorded in the last seven days.\""));
    assert!(overview.contains("\"text\": \"0\""));
    assert!(overview.contains("\"text\": \"00:00\""));
    assert!(overview.contains("\"text\": \"Focus activity\""));
    let history = app.render(
        r#"[{"t":0.1,"type":"tap","key":"History"}]"#,
        "1.5",
        "600x500",
    );
    assert!(history.contains("Completed and interrupted sessions will appear here."));
    assert!(!history.contains("\"key\": \"history-load-more\""));
}

#[test]
fn history_filter_and_vietnamese_labels_follow_generated_dates() {
    let app = IsolatedApp::new("history-filter-locale");
    app.generate("small");
    let config = app.root.join("focustime/settings.conf");
    fs::write(&config, "locale=vi-VN\nappearance=dark\n").unwrap();
    let today = history::get_page(
        &Database::open(&app.database()).unwrap(),
        focustime::database::date::DateRange::Today,
        local_today(),
        0,
    )
    .unwrap();
    let tree = app.render(
        r#"[{"t":0.1,"type":"tap","key":"History"},{"t":0.3,"type":"tap","key":"history-range-trigger"},{"t":0.5,"type":"tap","key":"history-range-option-today"}]"#,
        "1.5",
        "600x500",
    );
    assert!(tree.contains("\"text\": \"Hôm nay\""));
    assert!(tree.contains("\"text\": \"Tổng thời gian đã ghi\""));
    assert_eq!(
        tree.split("\"elements\": [")
            .nth(1)
            .unwrap()
            .matches("\"key\": \"history-session-")
            .count(),
        today.sessions.len()
    );
    let overview = app.render("[]", "1.5", "600x500");
    assert!(overview.contains("\"text\": \"Hoạt động tập trung hằng ngày\""));
}

#[test]
fn large_generated_history_loads_a_second_page_after_press() {
    let app = IsolatedApp::new("pagination");
    app.generate("large");
    let first = app.render(
        r#"[{"t":0.1,"type":"tap","key":"History"}]"#,
        "2",
        "1080x660",
    );
    assert!(first.contains("\"key\": \"history-load-more\""));
    let second = app.render(
        r#"[{"t":0.1,"type":"tap","key":"History"},{"t":0.7,"type":"scroll","key":"history-scroll","dy":-20000,"dur":0.3},{"t":1.2,"type":"tap","key":"history-load-more"}]"#,
        "3",
        "1080x660",
    );
    assert!(
        second
            .split("\"elements\": [")
            .nth(1)
            .unwrap()
            .matches("\"key\": \"history-session-")
            .count()
            >= 200
    );
}

#[test]
fn settings_controls_persist_appearance_duration_and_motion() {
    let app = IsolatedApp::new("settings-regression");
    let script = r#"[
      {"t":0.1,"type":"tap","key":"Settings"},
      {"t":0.3,"type":"tap","key":"segment1"},
      {"t":0.5,"type":"tap","key":"focus-duration-+"},
      {"t":0.7,"type":"scroll","key":"settings-scroll","dy":-600,"dur":0.3},
      {"t":1.2,"type":"tap","key":"reduce-motion"}
    ]"#;
    let tree = app.render(script, "2", "1080x660");
    assert!(tree.contains("\"key\": \"reduce-motion\""));
    let saved = Settings::load_from(&app.root.join("focustime/settings.conf"));
    assert_eq!(saved.appearance, Appearance::Light);
    assert_eq!(saved.focus_minutes, 26);
    assert!(saved.reduce_motion);
}
