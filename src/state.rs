pub struct State {
    pub on: bool,
    pub settings: crate::settings::Settings,
    pub timer: crate::timer::Timer,
    pub clock: f64,
    pub navigation: Navigation,
    pub completed_focus_sessions: u32,
}

impl Default for State {
    fn default() -> Self {
        let settings = crate::settings::Settings::load();
        let timer = crate::timer::Timer::with_durations(
            settings.focus_minutes,
            settings.short_minutes,
            settings.long_minutes,
        );
        Self {
            on: false,
            settings,
            timer,
            clock: 0.0,
            navigation: Navigation::default(),
            completed_focus_sessions: 0,
        }
    }
}

impl State {
    pub fn save_settings(&self) {
        if let Err(error) = self.settings.save() {
            eprintln!("Could not save settings: {error}");
        }
    }
    pub fn sync_timer_durations(&mut self) {
        self.timer.set_durations(
            self.settings.focus_minutes,
            self.settings.short_minutes,
            self.settings.long_minutes,
        );
        self.save_settings();
    }
    pub fn tick_timer(&mut self, now: f64) -> bool {
        if !self.timer.tick(now) {
            return false;
        }
        use crate::timer::TimerMode;
        match self.timer.mode {
            TimerMode::Pomodoro => {
                self.completed_focus_sessions += 1;
                let mode = if self.completed_focus_sessions % self.settings.long_interval == 0 {
                    TimerMode::LongBreak
                } else {
                    TimerMode::ShortBreak
                };
                self.timer.select_mode(mode);
            }
            _ => self.timer.select_mode(TimerMode::Pomodoro),
        }
        true
    }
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

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TypeButton {
    #[default]
    Default,
    Outline,
    Secondary,
    Ghost,
    Destructive,
}
