use crate::state::TimerMode;

#[derive(Debug)]
pub struct Timer {
    pub mode: TimerMode,
    remaining: f64,
    started_at: Option<f64>,
}

impl Default for Timer {
    fn default() -> Self {
        Self {
            mode: TimerMode::Pomodoro,
            remaining: TimerMode::Pomodoro.seconds() as f64,
            started_at: None,
        }
    }
}

impl Timer {
    pub fn remaining(&self, now: f64) -> f64 {
        match self.started_at {
            Some(started) => (self.remaining - (now - started).max(0.0)).max(0.0),
            None => self.remaining,
        }
    }

    pub fn displayed_seconds(&self, now: f64) -> u64 {
        self.remaining(now).ceil() as u64
    }

    pub fn is_running(&self) -> bool {
        self.started_at.is_some()
    }

    pub fn start(&mut self, now: f64) {
        if self.started_at.is_none() {
            if self.remaining == 0.0 {
                self.reset();
            }
            self.started_at = Some(now);
        }
    }

    pub fn pause(&mut self, now: f64) {
        if self.is_running() {
            self.remaining = self.remaining(now);
            self.started_at = None;
        }
    }

    pub fn reset(&mut self) {
        self.remaining = self.mode.seconds() as f64;
        self.started_at = None;
    }

    pub fn select_mode(&mut self, mode: TimerMode) {
        if self.mode != mode {
            self.mode = mode;
            self.reset();
        }
    }

    pub fn tick(&mut self, now: f64) -> bool {
        if self.is_running() && self.remaining(now) <= 0.0 {
            self.remaining = 0.0;
            self.started_at = None;
            return true;
        }
        false
    }

    pub fn next_wake(&self, now: f64) -> Option<f64> {
        if !self.is_running() {
            return None;
        }
        let remaining = self.remaining(now);
        if remaining <= 0.0 {
            return Some(now);
        }
        let fraction = remaining.fract();
        Some(now + if fraction == 0.0 { 1.0 } else { fraction })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
        timer.start(11.0); // A second Start cannot move the deadline.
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
}
