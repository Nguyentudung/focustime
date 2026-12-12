//! Preserved focused logic checks, kept outside production modules.

use focustime::{
    font::{DEFAULT_SANS, resolve_family, sans_stack},
    localization::text,
    settings::{Locale, Settings},
    timer::Timer,
    utils::time::format_time,
};
use std::fs;

#[path = "../src/localization/loader.rs"]
mod locale_loader;

#[test]
fn wake_deadline_tracks_the_next_displayed_second() {
    let mut timer = Timer::default();
    assert_eq!(timer.next_wake(0.0), None);
    timer.start(10.0);
    assert_eq!(timer.next_wake(10.0), Some(11.0));
    assert_eq!(timer.next_wake(10.25), Some(11.0));
    assert_eq!(timer.next_wake(1510.0), Some(1510.0));
    timer.pause(10.25);
    assert_eq!(timer.next_wake(20.0), None);
}

#[test]
fn changing_durations_defers_reset_until_a_running_session_stops() {
    let mut timer = Timer::default();
    timer.start(0.0);
    timer.set_durations(30, 6, 16);
    assert_eq!(timer.displayed_seconds(1.0), 1499);
    timer.pause(1.0);
    timer.set_durations(30, 6, 16);
    assert_eq!(timer.displayed_seconds(100.0), 1800);
}

#[test]
fn backward_clock_values_do_not_increase_remaining_time() {
    let mut timer = Timer::default();
    timer.start(10.0);
    assert_eq!(timer.displayed_seconds(5.0), 1500);
    assert!(!timer.tick(5.0));
}

#[test]
fn chosen_font_escapes_css_family_delimiters() {
    assert_eq!(sans_stack(Some("A\\B\"C")), "\"A\\\\B\\\"C\", Inter");
    assert_eq!(sans_stack(Some("  ")), DEFAULT_SANS);
}

#[test]
fn saved_font_name_uses_installed_casing_or_falls_back() {
    let installed = vec!["Noto Sans".to_owned()];
    assert_eq!(
        resolve_family(Some("noto sans"), &installed),
        Some("Noto Sans".to_owned())
    );
    assert_eq!(resolve_family(Some("missing"), &installed), None);
}

#[test]
fn parsing_accepts_boundaries_and_rejects_non_finite_or_out_of_range_values() {
    let valid = Settings::parse(
        "focus_minutes=180\nshort_minutes=1\nlong_minutes=120\nlong_interval=12\nanimation_speed=0.5\n",
    );
    assert_eq!(
        (valid.focus_minutes, valid.short_minutes, valid.long_minutes),
        (180, 1, 120)
    );
    assert_eq!(valid.long_interval, 12);
    assert_eq!(valid.animation_speed, 0.5);
    let invalid = Settings::parse(
        "focus_minutes=181\nshort_minutes=-1\nlong_minutes=NaN\nlong_interval=1\nanimation_speed=inf\n",
    );
    assert_eq!(invalid, Settings::default());
}

#[test]
fn loading_missing_file_uses_defaults_and_saving_to_directory_returns_error() {
    let dir = std::env::temp_dir().join(format!("focustime-settings-unit-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    assert_eq!(
        Settings::load_from(&dir.join("missing.conf")),
        Settings::default()
    );
    assert!(Settings::default().save_to(&dir).is_err());
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn malformed_bundled_resource_is_rejected_during_loading() {
    assert!(std::panic::catch_unwind(|| locale_loader::load("en-US", "broken = {")).is_err());
}

#[test]
fn unknown_translation_key_remains_visible_for_both_locales() {
    for locale in Locale::SUPPORTED {
        assert_eq!(text(locale, "not-a-focus-time-key"), "not-a-focus-time-key");
    }
}

#[test]
fn formats_zero_minute_boundary_and_long_durations() {
    assert_eq!(format_time(0), "00:00");
    assert_eq!(format_time(59), "00:59");
    assert_eq!(format_time(60), "01:00");
    assert_eq!(format_time(6000), "100:00");
}
