#[path = "../src/state.rs"]
mod state;
#[path = "../src/timer.rs"]
mod timer;

use state::{Navigation, Page, State, TimerMode};

#[test]
fn navigation_transitions_preserve_shared_state() {
    let mut app = State::default();
    app.timer.select_mode(TimerMode::ShortBreak);
    for page in [Page::Timer, Page::History, Page::Settings, Page::Dashboard] {
        app.navigation.select(page);
        app.navigation.toggle();
        assert_eq!(app.navigation.page, page);
        assert_eq!(app.timer.mode, TimerMode::ShortBreak);
    }
    assert_eq!(app.navigation, Navigation::default());
}

#[test]
fn running_timer_survives_navigation_and_pause() {
    let mut app = State::default();
    app.navigation.select(Page::Timer);
    app.timer.start(10.0);
    app.navigation.select(Page::Dashboard);
    assert!(app.timer.is_running());
    app.navigation.select(Page::Timer);
    assert_eq!(app.timer.displayed_seconds(13.0), 1497);
    app.timer.pause(13.0);
    app.navigation.select(Page::History);
    assert_eq!(app.timer.displayed_seconds(100.0), 1497);
}
