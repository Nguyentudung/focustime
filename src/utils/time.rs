use crate::state::TimerMode;

pub fn duration_seconds(mode: TimerMode) -> u64 {
    match mode {
        TimerMode::Pomodoro => 1500,  // 25 minute
        TimerMode::ShortBreak => 300, // 5 minute
        TimerMode::LongBreak => 1200, // 20 minute
    }
}

pub fn format_time(total_seconds: u64) -> String {
    let minutes = total_seconds / 60;
    let seconds = total_seconds % 60;

    format!("{minutes:02}:{seconds:02}")
}

pub fn countdown() {}
