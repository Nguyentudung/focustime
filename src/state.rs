#[derive(Default)]
pub struct State {
    pub on: bool,
    pub appearance: usize,
    pub time_mode: TimerMode,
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

#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum TimerMode {
    #[default]
    Pomodoro,
    ShortBreak,
    LongBreak,
}
