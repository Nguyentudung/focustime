mod common;
use common::font;
use common::localization;
use common::settings;
use common::timer;

use timer::{Timer, TimerMode};

#[test]
fn durations_and_initial_state() {
    for (mode, seconds) in [
        (TimerMode::Pomodoro, 1500),
        (TimerMode::ShortBreak, 300),
        (TimerMode::LongBreak, 900),
    ] {
        let mut timer = Timer::default();
        timer.select_mode(mode);
        assert_eq!(timer.displayed_seconds(0.0), seconds);
        assert!(!timer.is_running());
    }
}

#[test]
fn start_pause_resume_and_reset() {
    let mut timer = Timer::default();
    timer.start(10.0);
    timer.start(11.0);
    assert!(timer.is_running());
    assert_eq!(timer.displayed_seconds(12.25), 1498);
    timer.pause(12.25);
    assert_eq!(timer.displayed_seconds(500.0), 1498);
    timer.start(500.0);
    assert_eq!(timer.displayed_seconds(501.0), 1497);
    timer.reset();
    assert_eq!(timer.displayed_seconds(900.0), 1500);
    assert!(!timer.is_running());
}

#[test]
fn switching_modes_stops_and_resets() {
    let mut timer = Timer::default();
    timer.select_mode(TimerMode::ShortBreak);
    assert_eq!(timer.displayed_seconds(0.0), 300);
    timer.start(0.0);
    timer.select_mode(TimerMode::LongBreak);
    assert_eq!(timer.displayed_seconds(100.0), 900);
    assert!(!timer.is_running());
}

#[test]
fn completion_clamps_at_zero() {
    let mut timer = Timer::default();
    timer.start(0.0);
    assert_eq!(timer.displayed_seconds(1501.0), 0);
    assert!(timer.tick(1501.0));
    assert!(!timer.is_running());
    assert_eq!(timer.displayed_seconds(9000.0), 0);
    timer.start(9000.0);
    assert!(timer.is_running());
    assert_eq!(timer.displayed_seconds(9000.0), 1500);
}
