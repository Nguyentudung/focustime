pub struct State {
    pub on: bool,
    pub settings: crate::settings::Settings,
    pub font_families: Vec<String>,
    pub font_select_open: bool,
    pub language_select_open: bool,
    pub font_applied: bool,
    pub timer: crate::timer::Timer,
    pub clock: f64,
    pub navigation: Navigation,
    pub completed_focus_sessions: u32,
}

impl Default for State {
    fn default() -> Self {
        let mut settings = crate::settings::Settings::load();
        let font_families = crate::font::available_families();
        settings.font_family =
            crate::font::resolve_family(settings.font_family.as_deref(), &font_families);
        let timer = crate::timer::Timer::with_durations(
            settings.focus_minutes,
            settings.short_minutes,
            settings.long_minutes,
        );
        Self {
            on: false,
            settings,
            font_families,
            font_select_open: false,
            language_select_open: false,
            font_applied: false,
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
            let mut args = fluent_bundle::FluentArgs::new();
            args.set("error", error.to_string());
            eprintln!(
                "{}",
                crate::localization::text_with(
                    self.settings.locale,
                    "error-save-settings",
                    Some(&args)
                )
            );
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
