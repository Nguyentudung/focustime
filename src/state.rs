//! Shared application state, navigation, and session transitions.

/// State shared by Rune views and control callbacks.
pub struct State {
    /// Development scene flag used by the Rune tooling scene.
    pub on: bool,
    /// Persisted preferences currently shown by the UI.
    pub settings: crate::settings::Settings,
    /// Installed families offered by the font picker.
    pub font_families: Vec<String>,
    /// Whether the font Select popup is open.
    pub font_select_open: bool,
    /// Whether the language Select popup is open.
    pub language_select_open: bool,
    /// Prevents reapplying a restored font on every Rune poll.
    pub font_applied: bool,
    /// Current countdown and mode.
    pub timer: crate::timer::Timer,
    /// Last logical clock value supplied by Rune, in seconds.
    pub clock: f64,
    /// Selected page and expansion preference.
    pub navigation: Navigation,
    /// Count used to choose the configured long-break interval.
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
    /// Persists preferences, reporting failures in the active locale.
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
    /// Applies edited durations to the timer and saves preferences.
    pub fn sync_timer_durations(&mut self) {
        self.timer.set_durations(
            self.settings.focus_minutes,
            self.settings.short_minutes,
            self.settings.long_minutes,
        );
        self.save_settings();
    }
    /// Advances the timer and selects the next mode after completion.
    /// Returns whether a session finished at `now` on Rune’s logical clock.
    pub fn tick_timer(&mut self, now: f64) -> bool {
        if !self.timer.tick(now) {
            return false;
        }
        use crate::timer::TimerMode;
        match self.timer.mode {
            TimerMode::Pomodoro => {
                self.completed_focus_sessions += 1;
                let mode = if self
                    .completed_focus_sessions
                    .is_multiple_of(self.settings.long_interval)
                {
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
/// Destinations available in the sidebar.
pub enum Page {
    #[default]
    /// Empty dashboard canvas.
    Dashboard,
    /// Pomodoro countdown.
    Timer,
    /// Reserved history canvas.
    History,
    /// Appearance, timer, and motion preferences.
    Settings,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Page selection and user-controlled sidebar expansion.
pub struct Navigation {
    /// Current destination.
    pub page: Page,
    /// User preference; narrow windows may still compact automatically.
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
    /// Selects a page without changing timer or sidebar state.
    pub fn select(&mut self, page: Page) {
        self.page = page;
    }
    /// Toggles the stored sidebar expansion preference.
    pub fn toggle(&mut self) {
        self.expanded = !self.expanded;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
/// Visual variants supported by the FocusTime button wrapper.
pub enum TypeButton {
    #[default]
    /// Accent-filled primary action.
    Default,
    /// Accent outline action.
    Outline,
    /// Neutral filled action.
    Secondary,
    /// Accent text action without a fill.
    Ghost,
    /// Destructive filled action.
    Destructive,
}
