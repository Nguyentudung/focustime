#[path = "../src/state.rs"]
mod state;

use state::{Navigation, Page, State, TimerMode};

#[test]
fn navigation_transitions_preserve_shared_state() {
    let mut app = State::default();
    app.time_mode = TimerMode::ShortBreak;
    for page in [Page::Timer, Page::History, Page::Settings, Page::Dashboard] {
        app.navigation.select(page);
        app.navigation.toggle();
        assert_eq!(app.navigation.page, page);
        assert_eq!(app.time_mode, TimerMode::ShortBreak);
    }
    assert_eq!(app.navigation, Navigation::default());
}
