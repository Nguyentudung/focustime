#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum TimerMode {
    #[default]
    Pomodoro,
    ShortBreak,
    LongBreak,
}

impl TimerMode {
    pub fn seconds(self) -> u64 {
        match self {
            Self::Pomodoro => 1500,
            Self::ShortBreak => 300,
            Self::LongBreak => 900,
        }
    }
}

#[derive(Debug)]
pub struct Timer {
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
    pub fn with_durations(focus: u32, short: u32, long: u32) -> Self {
        let mut timer = Self::default();
        timer.durations = [focus, short, long];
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
    pub fn set_durations(&mut self, focus: u32, short: u32, long: u32) {
        self.durations = [focus, short, long];
        if !self.is_running() {
            self.reset();
        }
    }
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
        self.remaining = self.duration();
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
