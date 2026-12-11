//! Start, pause, resume, and reset controls for the active timer.

use crate::localization as l10n;
use crate::state::{State, TypeButton};
use crate::ui::components::button::button;
use rune::{El, row};

/// Builds localized start/pause and reset actions for the current session.
pub fn timercontrols(dark: bool, running: bool, settings: &crate::settings::Settings) -> El {
    let start_label = l10n::text(
        settings.locale,
        if running {
            "action-pause"
        } else {
            "action-start"
        },
    );
    let reset_label = l10n::text(settings.locale, "action-reset");
    let start = button(
        dark,
        &start_label,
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
        &reset_label,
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
