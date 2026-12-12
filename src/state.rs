//! Shared application state, navigation, and session transitions.

use crate::{
    database::{
        date::{DateRange, local_today},
        history::HistoryPage,
        overview::Overview,
        worker::{DatabaseClient, Event},
    },
    session::{SessionTracker, unix_now},
    timer::TimerMode,
};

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
    /// Active-time accounting for the current countdown.
    pub session_tracker: SessionTracker,
    /// Background SQLite service, absent in pure state tests or after startup failure.
    pub database: Option<DatabaseClient>,
    /// Latest database failure shown by the data pages.
    pub database_error: Option<String>,
    /// Selected History filter.
    pub history_range: DateRange,
    /// Loaded History entries and summary.
    pub history_page: Option<HistoryPage>,
    /// Whether a History request is in flight.
    pub history_loading: bool,
    /// Loaded seven-day Overview metrics.
    pub overview: Option<Overview>,
    /// Whether an Overview request is in flight.
    pub overview_loading: bool,
    /// Whether History's date-range Select is open.
    pub history_filter_open: bool,
    history_generation: u64,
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
            session_tracker: SessionTracker::default(),
            database: None,
            database_error: None,
            history_range: DateRange::AllTime,
            history_page: None,
            history_loading: false,
            overview: None,
            overview_loading: false,
            history_filter_open: false,
            history_generation: 0,
        }
    }
}

impl State {
    /// Creates an interactive state with SQLite initialized on a worker thread.
    pub fn new_app() -> Self {
        let mut state = Self::default();
        match DatabaseClient::start_user() {
            Ok(database) => state.database = Some(database),
            Err(error) => state.database_error = Some(error.to_string()),
        }
        state
    }

    fn write_session(&mut self, write: crate::database::SessionWrite, final_write: bool) {
        if let Some(database) = &self.database {
            let result = if final_write {
                database.finish(write)
            } else {
                database.checkpoint(write)
            };
            if let Err(error) = result {
                self.database_error = Some(error);
            }
        }
    }

    /// Starts a new tracked session or resumes the current paused one.
    pub fn start_timer(&mut self, now: f64) {
        self.timer.start(now);
        if let Some(write) = self.session_tracker.start(
            self.timer.mode.into(),
            self.timer.remaining(now).ceil() as u32,
            now,
            unix_now(),
        ) && let Some(database) = &self.database
            && let Err(error) = database.insert(write)
        {
            self.database_error = Some(error);
        }
    }

    /// Pauses the countdown without counting the following idle time.
    pub fn pause_timer(&mut self, now: f64) {
        if let Some(write) = self.session_tracker.pause(now, unix_now()) {
            self.write_session(write, false);
        }
        self.timer.pause(now);
    }

    fn interrupt_session(&mut self, now: f64) {
        if let Some(write) = self.session_tracker.interrupt(now, unix_now()) {
            if write.active_seconds == 0 {
                if let Some(database) = &self.database
                    && let Err(error) = database.discard(write.key)
                {
                    self.database_error = Some(error);
                }
            } else {
                self.write_session(write, true);
                self.refresh_data();
            }
        }
    }

    /// Resets the timer and records meaningful active time as interrupted.
    pub fn reset_timer(&mut self, now: f64) {
        self.interrupt_session(now);
        self.timer.reset();
    }

    /// Changes mode and interrupts a started countdown only when the mode differs.
    pub fn select_timer_mode(&mut self, mode: TimerMode, now: f64) {
        if self.timer.mode != mode {
            self.interrupt_session(now);
            self.timer.select_mode(mode);
        }
    }

    /// Enqueues at most one active-time checkpoint per elapsed whole second.
    pub fn checkpoint_timer(&mut self, now: f64) {
        if let Some(write) = self.session_tracker.checkpoint(now, unix_now()) {
            self.write_session(write, false);
        }
    }

    /// Drains completed SQLite work without blocking Rune's render thread.
    pub fn poll_database(&mut self) -> bool {
        let Some(database) = &mut self.database else {
            return false;
        };
        let events = database.drain();
        let changed = !events.is_empty();
        for event in events {
            match event {
                Event::Ready => self.refresh_data(),
                Event::Unavailable(error) | Event::WriteError(error) => {
                    eprintln!("{error}");
                    self.database_error = Some(error);
                    self.history_loading = false;
                    self.overview_loading = false;
                }
                Event::History {
                    generation,
                    offset,
                    result,
                } => {
                    if generation != self.history_generation {
                        continue;
                    }
                    self.history_loading = false;
                    match result {
                        Ok(mut page) => {
                            if offset > 0 {
                                if let Some(existing) = &mut self.history_page {
                                    existing.sessions.append(&mut page.sessions);
                                    existing.has_more = page.has_more;
                                    existing.total_tracked_seconds = page.total_tracked_seconds;
                                    existing.completed_focus_sessions =
                                        page.completed_focus_sessions;
                                }
                            } else {
                                self.history_page = Some(page);
                            }
                        }
                        Err(error) => {
                            eprintln!("{error}");
                            self.database_error = Some(error);
                        }
                    }
                }
                Event::Overview(result) => {
                    self.overview_loading = false;
                    match result {
                        Ok(overview) => self.overview = Some(overview),
                        Err(error) => {
                            eprintln!("{error}");
                            self.database_error = Some(error);
                        }
                    }
                }
            }
        }
        changed
    }

    /// Whether a short Rune wake is needed for pending background reads.
    pub fn database_pending(&self) -> bool {
        self.database
            .as_ref()
            .is_some_and(DatabaseClient::has_pending)
    }

    /// Selects a page and requests its database-backed content when needed.
    pub fn select_page(&mut self, page: Page) {
        self.navigation.select(page);
        match page {
            Page::Dashboard if self.overview.is_none() && !self.overview_loading => {
                self.request_overview()
            }
            Page::History if self.history_page.is_none() && !self.history_loading => {
                self.request_history(0)
            }
            _ => {}
        }
    }

    fn request_overview(&mut self) {
        if let Some(database) = &mut self.database {
            match database.overview(local_today()) {
                Ok(()) => self.overview_loading = true,
                Err(error) => self.database_error = Some(error),
            }
        }
    }

    fn request_history(&mut self, offset: usize) {
        if let Some(database) = &mut self.database {
            match database.history(
                self.history_range,
                local_today(),
                offset,
                self.history_generation,
            ) {
                Ok(()) => self.history_loading = true,
                Err(error) => self.database_error = Some(error),
            }
        }
    }

    /// Changes History's calendar range and reloads its first page.
    pub fn set_history_range(&mut self, range: DateRange) {
        if self.history_range != range {
            self.history_range = range;
            self.history_generation += 1;
            self.history_page = None;
            self.request_history(0);
        }
    }

    /// Requests the next 100 entries without blocking the UI.
    pub fn load_more_history(&mut self) {
        if !self.history_loading {
            let offset = self
                .history_page
                .as_ref()
                .filter(|page| page.has_more)
                .map(|page| page.sessions.len());
            if let Some(offset) = offset {
                self.request_history(offset);
            }
        }
    }

    fn refresh_data(&mut self) {
        self.history_generation += 1;
        self.history_page = None;
        self.request_history(0);
        self.request_overview();
    }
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
        if !self.timer.is_running() && self.session_tracker.has_session() {
            self.interrupt_session(self.clock);
        }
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
        if let Some(write) = self.session_tracker.complete(now, unix_now()) {
            self.write_session(write, true);
            self.refresh_data();
        }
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

impl Drop for State {
    fn drop(&mut self) {
        if let Some(write) = self.session_tracker.interrupt(self.clock, unix_now()) {
            if write.active_seconds > 0 {
                self.write_session(write, true);
            } else if let Some(database) = &self.database {
                let _ = database.discard(write.key);
            }
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
/// Destinations available in the sidebar.
pub enum Page {
    #[default]
    /// Seven-day Overview dashboard.
    Dashboard,
    /// Pomodoro countdown.
    Timer,
    /// Recorded session history.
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
