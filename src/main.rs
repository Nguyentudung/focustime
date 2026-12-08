#![forbid(unsafe_code)]

mod state;
mod ui;
mod utils;

use rune::AppSpec;

fn main() {
    rune::run(AppSpec::<state::State> {
        scenes: &[("on", |s| s.on = true)],
        ..AppSpec::new(
            "Focustime",
            (1080.0, 660.0),
            state::State::default,
            ui::view::view,
        )
    });
}
