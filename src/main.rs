#![forbid(unsafe_code)]

//! FocusTime desktop entry point and Rune polling lifecycle.

use focustime::{font, state, ui};
use rune::AppSpec;

fn main() {
    rune::run(AppSpec::<state::State> {
        scenes: &[("on", |s| s.on = true)],
        poll: Some(|s, now, tx| {
            // Rune's original Inter default needs no override; only a restored
            // explicit choice must be applied after the window is available.
            if !s.font_applied {
                if let Some(family) = s.settings.font_family.as_deref() {
                    tx.set_font_families(font::sans_stack(Some(family)), font::DEFAULT_MONO);
                }
                s.font_applied = true;
            }
            let before = s.timer.displayed_seconds(s.clock);
            // Derive elapsed time from Rune's logical clock, not redraw count.
            s.clock = now;
            let completed = s.tick_timer(now);
            if !completed {
                s.checkpoint_timer(now);
            }
            let database_changed = s.poll_database();
            if let Some(due) = s.timer.next_wake(now) {
                tx.wake_at(due);
            }
            if s.database_pending() {
                tx.wake_at(now + 0.1);
            }
            completed || database_changed || s.timer.displayed_seconds(now) != before
        }),
        ..AppSpec::new(
            "FocusTime",
            (1080.0, 660.0),
            state::State::new_app,
            ui::view::view,
        )
    });
}
