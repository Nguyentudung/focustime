#![forbid(unsafe_code)]

mod font;
mod localization;
mod settings;
mod state;
mod timer;
mod ui;
mod utils;

use rune::AppSpec;

fn main() {
    rune::run(AppSpec::<state::State> {
        scenes: &[("on", |s| s.on = true)],
        poll: Some(|s, now, tx| {
            if !s.font_applied {
                if let Some(family) = s.settings.font_family.as_deref() {
                    tx.set_font_families(font::sans_stack(Some(family)), font::DEFAULT_MONO);
                }
                s.font_applied = true;
            }
            let before = s.timer.displayed_seconds(s.clock);
            s.clock = now;
            let completed = s.tick_timer(now);
            if let Some(due) = s.timer.next_wake(now) {
                tx.wake_at(due);
            }
            completed || s.timer.displayed_seconds(now) != before
        }),
        ..AppSpec::new(
            "FocusTime",
            (1080.0, 660.0),
            state::State::default,
            ui::view::view,
        )
    });
}
