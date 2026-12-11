#[allow(dead_code)]
#[path = "../src/font.rs"]
mod font;
#[allow(dead_code)]
#[path = "../src/localization/mod.rs"]
mod localization;
#[allow(dead_code)]
#[path = "../src/settings.rs"]
mod settings;
#[allow(dead_code)]
#[path = "../src/state.rs"]
mod state;
#[allow(dead_code)]
#[path = "../src/timer.rs"]
mod timer;

use settings::{Accent, Appearance, Locale, Settings};
use timer::TimerMode;

#[test]
fn defaults_and_invalid_values_are_safe() {
    let defaults = Settings::default();
    assert_eq!(defaults.accent, Accent::Blue);
    assert_eq!(defaults.appearance, Appearance::Auto);
    assert_eq!(defaults.locale, Locale::English);
    assert_eq!(defaults.focus_minutes, 25);
    assert_eq!(defaults.animation_speed, 1.0);
    let parsed = Settings::parse(
        "appearance=dark\naccent=green\nfocus_minutes=0\nlong_interval=8\nanimation_speed=NaN\nreduce_motion=true\n",
    );
    assert_eq!(parsed.appearance, Appearance::Dark);
    assert_eq!(parsed.accent, Accent::Green);
    assert_eq!(parsed.focus_minutes, 25);
    assert_eq!(parsed.long_interval, 8);
    assert_eq!(parsed.animation_speed, 1.0);
    assert!(parsed.reduce_motion);
    assert_eq!(Settings::parse("locale=unknown\n").locale, Locale::English);
}

#[test]
fn configured_duration_and_break_interval_drive_timer() {
    let mut app = state::State::default();
    app.settings.focus_minutes = 1;
    app.settings.short_minutes = 2;
    app.settings.long_minutes = 3;
    app.settings.long_interval = 2;
    app.timer.set_durations(1, 2, 3);
    assert_eq!(app.timer.displayed_seconds(0.0), 60);
    app.timer.start(0.0);
    assert!(app.tick_timer(60.0));
    assert_eq!(app.timer.mode, TimerMode::ShortBreak);
    assert_eq!(app.timer.displayed_seconds(60.0), 120);
    app.timer.start(60.0);
    assert!(app.tick_timer(180.0));
    assert_eq!(app.timer.mode, TimerMode::Pomodoro);
    app.timer.start(180.0);
    assert!(app.tick_timer(240.0));
    assert_eq!(app.timer.mode, TimerMode::LongBreak);
    assert_eq!(app.timer.displayed_seconds(240.0), 180);
}

#[test]
fn settings_round_trip_on_disk() {
    let path = std::env::temp_dir().join(format!(
        "focustime-settings-test-{}.conf",
        std::process::id()
    ));
    let expected = Settings {
        appearance: Appearance::Light,
        accent: Accent::Pink,
        locale: Locale::Vietnamese,
        font_family: Some("Noto Sans".to_owned()),
        focus_minutes: 42,
        short_minutes: 7,
        long_minutes: 18,
        long_interval: 6,
        animation_speed: 1.25,
        reduce_motion: true,
    };
    expected.save_to(&path).unwrap();
    assert_eq!(Settings::load_from(&path), expected);
    std::fs::remove_file(path).unwrap();
}
