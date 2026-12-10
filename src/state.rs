#[derive(Default)]
pub struct State {
    pub on: bool,
    pub appearance: usize,
    pub time_mode: TimerMode,
    pub navigation: Navigation,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Dashboard,
    Timer,
    History,
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Navigation {
    pub page: Page,
    pub expanded: bool,
}

impl Default for Navigation {
    fn default() -> Self {
        Self {
            page: Page::Dashboard,
            expanded: true,
        }
    }
}

impl Navigation {
    pub fn select(&mut self, page: Page) {
        self.page = page;
    }
    pub fn toggle(&mut self) {
        self.expanded = !self.expanded;
    }
}

#[cfg(test)]
mod tests {
    use super::{Navigation, Page, State, TimerMode};

    #[test]
    fn navigation_defaults_to_expanded_dashboard() {
        let nav = Navigation::default();
        assert_eq!(nav.page, Page::Dashboard);
        assert!(nav.expanded);
    }

    #[test]
    fn selecting_and_toggling_are_independent() {
        let mut state = State::default();
        state.time_mode = TimerMode::LongBreak;
        for page in [Page::Timer, Page::History, Page::Settings, Page::Dashboard] {
            state.navigation.select(page);
            assert_eq!(state.navigation.page, page);
            state.navigation.toggle();
            assert_eq!(state.navigation.page, page);
        }
        assert!(state.navigation.expanded);
        assert_eq!(state.time_mode, TimerMode::LongBreak);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TypeButton {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TimerMode {
    #[default]
    Pomodoro,
    ShortBreak,
    LongBreak,
}
