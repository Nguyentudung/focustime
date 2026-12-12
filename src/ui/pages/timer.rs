//! Timer page composition and mode selection.

use crate::localization as l10n;
use crate::state::State;
use crate::timer::TimerMode;
use crate::ui::components::{
    page_surface::page_surface, segmentedcontrol::segmentedcontrol, timercontrols::timercontrols,
};
use crate::ui::theme;
use crate::utils::time;
use rune::{Cx, El, Tx, col};
use rune_kit::SegmentedMetrics;

/// Composes mode selection, countdown display, and timer actions.
pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let locale = s.settings.locale;
    let modes = [
        l10n::text(locale, "timer-mode-focus"),
        l10n::text(locale, "timer-mode-short-break"),
        l10n::text(locale, "timer-mode-long-break"),
    ];
    let mode_labels = [modes[0].as_str(), modes[1].as_str(), modes[2].as_str()];

    let dark = match s.settings.appearance {
        crate::settings::Appearance::Auto => cx.system_dark(),
        crate::settings::Appearance::Light => false,
        crate::settings::Appearance::Dark => true,
    };

    let k = theme::kit(dark, &s.settings);

    let width = 328.0;

    // Timer mode buttons use a taller, rounder track than the Settings picker.
    let metrics = Some(SegmentedMetrics {
        inset: 3.0,
        gap: 3.0,
        height: 48.0,
        radius: 24.0,
        ..SegmentedMetrics::kit(&k)
    });

    let selected = Some(match s.timer.mode {
        TimerMode::Pomodoro => 0,
        TimerMode::ShortBreak => 1,
        TimerMode::LongBreak => 2,
    });

    let display = time::format_time(s.timer.displayed_seconds(s.clock));

    page_surface("timer-page", dark)
        .child(col().w_full().h(96.0).center().child(segmentedcontrol(
            dark,
            &mode_labels,
            selected,
            width,
            metrics,
            &s.settings,
            |s: &mut State, i: usize, tx: &mut Tx| {
                s.clock = tx.clock();
                let mode = match i {
                    0 => TimerMode::Pomodoro,
                    1 => TimerMode::ShortBreak,
                    2 => TimerMode::LongBreak,
                    _ => s.timer.mode,
                };
                s.select_timer_mode(mode, s.clock);
            },
        )))
        .child(
            col().w_full().grow(1.0).center().child(
                col()
                    .w_full()
                    .grow(1.0)
                    .center()
                    .child(
                        rune::text(display.clone())
                            .font(rune::TextStyle::new(128.0, 800.0))
                            .color(theme::text(dark)),
                    )
                    .grow(1.0),
            ),
        )
        .child(col().w_full().h(96.0).center().child(timercontrols(
            dark,
            s.timer.is_running(),
            &s.settings,
        )))
}
