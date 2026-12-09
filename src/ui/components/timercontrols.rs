use crate::state::{State, TypeButton};
use crate::ui::components::button::button;
use rune::{El, row};

pub fn timercontrols(dark: bool) -> El {
    let start = button(
        dark,
        "Start",
        TypeButton::Default,
        128.0,
        None,
        |s: &mut State| {
            // Start timer
        },
    );

    let reset = button(
        dark,
        "Reset",
        TypeButton::Secondary,
        128.0,
        None,
        |s: &mut State| {
            // Reset timer
        },
    );

    row().center().gap(12.0).child(start).child(reset)
}
