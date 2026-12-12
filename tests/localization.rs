use focustime::{localization, settings::Locale};

use std::{fs, path::Path, process::Command};

use fluent_bundle::FluentArgs;

fn visible(value: String) -> String {
    value.replace(['\u{2068}', '\u{2069}'], "")
}

#[test]
fn both_locale_files_cover_every_active_ui_message() {
    let keys = [
        "nav-dashboard",
        "nav-timer",
        "nav-history",
        "nav-settings",
        "nav-collapse-sidebar",
        "nav-expand-sidebar",
        "timer-mode-focus",
        "timer-mode-short-break",
        "timer-mode-long-break",
        "action-start",
        "action-pause",
        "action-reset",
        "action-decrease",
        "action-increase",
        "settings-appearance",
        "settings-theme",
        "settings-theme-auto",
        "settings-theme-light",
        "settings-theme-dark",
        "settings-accent-color",
        "settings-accent-option",
        "accent-blue",
        "accent-purple",
        "accent-pink",
        "accent-orange",
        "accent-green",
        "accent-gray",
        "settings-font",
        "settings-font-family",
        "settings-font-system-default",
        "settings-language",
        "language-english",
        "language-vietnamese",
        "settings-timer",
        "settings-focus-duration",
        "settings-short-break-duration",
        "settings-long-break-duration",
        "settings-long-break-interval",
        "settings-adjust-value",
        "minutes-count",
        "sessions-count",
        "settings-motion",
        "settings-animation-speed",
        "settings-reduce-motion",
        "animation-speed-value",
        "error-save-settings",
        "overview-total-focus",
        "overview-completed",
        "overview-average",
        "overview-daily",
        "overview-distribution",
        "overview-no-activity",
        "contribution-title",
        "contribution-less",
        "contribution-more",
        "contribution-date",
        "contribution-completed-count",
        "month-jan",
        "month-feb",
        "month-mar",
        "month-apr",
        "month-may",
        "month-jun",
        "month-jul",
        "month-aug",
        "month-sep",
        "month-oct",
        "month-nov",
        "month-dec",
        "month-january",
        "month-february",
        "month-march",
        "month-april",
        "month-may-full",
        "month-june",
        "month-july",
        "month-august",
        "month-september",
        "month-october",
        "month-november",
        "month-december",
        "history-range-label",
        "history-today",
        "history-week",
        "history-month",
        "history-all",
        "history-total-tracked",
        "history-completed",
        "history-empty",
        "history-load-more",
        "history-active",
        "history-planned",
        "history-completed-status",
        "history-interrupted-status",
        "data-unavailable",
        "data-loading",
        "weekday-mon",
        "weekday-tue",
        "weekday-wed",
        "weekday-thu",
        "weekday-fri",
        "weekday-sat",
        "weekday-sun",
    ];
    for locale in Locale::SUPPORTED {
        let mut args = FluentArgs::new();
        args.set("count", 2);
        args.set("value", "1.25");
        args.set("color", "Blue");
        args.set("action", "Increase");
        args.set("setting", "focus duration");
        args.set("error", "disk full");
        args.set("month", "December");
        args.set("day", 12);
        args.set("year", 2026);
        for key in keys {
            let result = localization::text_with(locale, key, Some(&args));
            assert_ne!(result, key, "missing {key} in {}", locale.code());
            assert!(
                !result.contains("{$"),
                "unresolved argument in {key}: {result}"
            );
        }
    }
}

#[test]
fn fluent_variables_plural_rules_and_decimal_display_work() {
    assert_eq!(
        visible(localization::format_count(
            Locale::English,
            "sessions-count",
            1
        )),
        "1 session"
    );
    assert_eq!(
        visible(localization::format_count(
            Locale::English,
            "sessions-count",
            2
        )),
        "2 sessions"
    );
    assert_eq!(
        visible(localization::format_count(
            Locale::Vietnamese,
            "sessions-count",
            2
        )),
        "2 phiên"
    );
    assert_eq!(
        visible(localization::format_speed(Locale::English, 1.25)),
        "1.25×"
    );
    assert_eq!(
        visible(localization::format_speed(Locale::Vietnamese, 1.25)),
        "1,25×"
    );
    assert_eq!(Locale::from_code("unsupported"), Locale::English);
}

fn render(config: &Path, script: Option<&Path>, theme: &str, tree: &Path) -> String {
    let mut command = Command::new(env!("CARGO_BIN_EXE_focustime"));
    command
        .env("XDG_CONFIG_HOME", config)
        .env("XDG_DATA_HOME", config)
        .env("FOCUSTIME_DATA_HOME", config)
        .env("LOCALAPPDATA", config)
        .env("APPDATA", config);
    command.args(["--theme", theme, "--size", "1080x660"]);
    if let Some(script) = script {
        command.args(["--script", script.to_str().unwrap(), "--at", "1.2"]);
    }
    let output = command
        .args(["--tree", tree.to_str().unwrap()])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    fs::read_to_string(tree).unwrap()
}

#[test]
fn language_select_updates_ui_and_persists_in_light_and_dark() {
    for theme in ["light", "dark"] {
        let dir =
            std::env::temp_dir().join(format!("focustime-locale-{theme}-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let fresh = render(&dir, None, theme, &dir.join("fresh.json"));
        assert!(fresh.contains("\"text\": \"Overview\""));
        assert!(!fresh.contains("\"text\": \"Tổng quan\""));

        let choose = dir.join("choose.json");
        fs::write(&choose, r#"[{"t":0.1,"type":"tap","key":"Settings"},{"t":0.3,"type":"tap","key":"language-trigger"},{"t":0.6,"type":"tap","key":"language-option-vi-VN"}]"#).unwrap();
        let vietnamese = render(&dir, Some(&choose), theme, &dir.join("vietnamese.json"));
        assert!(!vietnamese.contains("General"));
        assert!(!vietnamese.contains("Launch at login"));
        for label in [
            "Tổng quan",
            "Bộ hẹn giờ",
            "Lịch sử",
            "Cài đặt",
            "Giao diện",
            "Ngôn ngữ",
            "Mặc định hệ thống",
        ] {
            assert!(
                vietnamese.contains(&format!("\"text\": \"{label}\"")),
                "missing {label} in {theme}"
            );
        }
        let saved = fs::read_to_string(dir.join("focustime/settings.conf")).unwrap();
        assert!(saved.contains("locale=vi-VN\n"));

        let timer_script = dir.join("timer.json");
        fs::write(&timer_script, r#"[{"t":0.1,"type":"tap","key":"Timer"}]"#).unwrap();
        let restarted = render(
            &dir,
            Some(&timer_script),
            theme,
            &dir.join("restarted.json"),
        );
        for label in ["Tập trung", "Nghỉ ngắn", "Nghỉ dài", "Bắt đầu", "Đặt lại"]
        {
            assert!(
                restarted.contains(&format!("\"text\": \"{label}\"")),
                "missing {label} after restart"
            );
        }

        fs::write(dir.join("focustime/settings.conf"), "locale=invalid\n").unwrap();
        let fallback = render(&dir, None, theme, &dir.join("fallback.json"));
        assert!(fallback.contains("\"text\": \"Overview\""));
        fs::remove_dir_all(dir).unwrap();
    }
}
