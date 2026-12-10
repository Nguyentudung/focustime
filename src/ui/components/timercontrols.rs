use crate::state::{State, TypeButton};
use crate::ui::components::button::button;
use rune::{El, row};

pub fn timercontrols(dark: bool, running: bool, settings: &crate::settings::Settings) -> El {
    let start = button(
        dark,
        if running { "Pause" } else { "Start" },
        TypeButton::Default,
        128.0,
        None,
        settings,
        |s: &mut State, tx| {
            s.clock = tx.clock();
            if s.timer.is_running() {
                s.timer.pause(s.clock);
            } else {
                s.timer.start(s.clock);
            }
            if let Some(due) = s.timer.next_wake(s.clock) {
                tx.wake_at(due);
            }
        },
    );

    let reset = button(
        dark,
        "Reset",
        TypeButton::Secondary,
        128.0,
        None,
        settings,
        |s: &mut State, _tx| {
            s.timer.reset();
        },
    );

    row().center().gap(12.0).child(start).child(reset)
}
