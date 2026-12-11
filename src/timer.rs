//! Logical-clock Pomodoro countdown, independent of Rune rendering.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
/// Focus or break phase represented by the countdown.
pub enum TimerMode {
    #[default]
    /// Focus session.
    Pomodoro,
    /// Short break.
    ShortBreak,
    /// Long break.
    LongBreak,
}

impl TimerMode {
    /// Returns the built-in duration for this mode in seconds.
    pub fn seconds(self) -> u64 {
        match self {
            Self::Pomodoro => 1500,
            Self::ShortBreak => 300,
            Self::LongBreak => 900,
        }
    }
}

#[derive(Debug)]
/// Countdown anchored to logical clock values, avoiding redraw drift.
pub struct Timer {
    /// Currently selected phase.
    pub mode: TimerMode,
    remaining: f64,
    started_at: Option<f64>,
    durations: [u32; 3],
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            mode: TimerMode::Pomodoro,
            remaining: TimerMode::Pomodoro.seconds() as f64,
            started_at: None,
            durations: [25, 5, 15],
        }
    }
}

impl Timer {
    /// Creates a stopped timer with the supplied minute durations.
    pub fn with_durations(focus: u32, short: u32, long: u32) -> Self {
        let mut timer = Self {
            durations: [focus, short, long],
            ..Self::default()
        };
        timer.reset();
        timer
    }
    fn duration(&self) -> f64 {
        let i = match self.mode {
            TimerMode::Pomodoro => 0,
            TimerMode::ShortBreak => 1,
            TimerMode::LongBreak => 2,
        };
        (self.durations[i] * 60) as f64
    }
    /// Stores new minute durations; a running session retains its current countdown.
    pub fn set_durations(&mut self, focus: u32, short: u32, long: u32) {
        self.durations = [focus, short, long];
        if !self.is_running() {
            self.reset();
        }
    }
    /// Returns nonnegative seconds remaining at logical time `now`.
    pub fn remaining(&self, now: f64) -> f64 {
        match self.started_at {
            Some(started) => (self.remaining - (now - started).max(0.0)).max(0.0),
            None => self.remaining,
        }
    }

    /// Rounds remaining time upward for the visible countdown.
    pub fn displayed_seconds(&self, now: f64) -> u64 {
        self.remaining(now).ceil() as u64
    }

    /// Reports whether the timer is counting down.
    pub fn is_running(&self) -> bool {
        self.started_at.is_some()
    }

    /// Starts or resumes at `now`; a completed timer begins a fresh session.
    pub fn start(&mut self, now: f64) {
        if self.started_at.is_none() {
            if self.remaining == 0.0 {
                self.reset();
            }
            self.started_at = Some(now);
        }
    }

    /// Freezes the remaining time at `now`.
    pub fn pause(&mut self, now: f64) {
        if self.is_running() {
            self.remaining = self.remaining(now);
            self.started_at = None;
        }
    }

    /// Stops and restores the selected mode’s configured duration.
    pub fn reset(&mut self) {
        self.remaining = self.duration();
        self.started_at = None;
    }

    /// Stops and resets when selecting a different phase.
    pub fn select_mode(&mut self, mode: TimerMode) {
        if self.mode != mode {
            self.mode = mode;
            self.reset();
        }
    }

    /// Clamps a completed countdown at zero; returns true only on completion.
    pub fn tick(&mut self, now: f64) -> bool {
        if self.is_running() && self.remaining(now) <= 0.0 {
            self.remaining = 0.0;
            self.started_at = None;
            return true;
        }
        false
    }

    /// Returns the next display-change deadline, or `None` while stopped.
    pub fn next_wake(&self, now: f64) -> Option<f64> {
        if !self.is_running() {
            return None;
        }
        let remaining = self.remaining(now);
        if remaining <= 0.0 {
            return Some(now);
        }
        // The ceil-based display changes at the next integer boundary.
        let fraction = remaining.fract();
        Some(now + if fraction == 0.0 { 1.0 } else { fraction })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
