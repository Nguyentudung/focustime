use crate::state::{State, TimerMode};
use crate::ui::components::{segmentedcontrol::segmentedcontrol, timercontrols::timercontrols};
use crate::ui::theme;
use crate::utils::time;
use rune::{Cx, El, Tx, col};
use rune_kit::{Kit, SegmentedMetrics};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let modes = ["Pomodoro", "Short break", "Long break"];

    let dark = match s.appearance {
        0 => cx.system_dark(),
        1 => false,
        2 => true,
        _ => cx.system_dark(),
    };

    let k = Kit::neutral(dark);

    let width = 328.0;

    // thiết lập cho segmentedcontrol
    let metrics = Some(SegmentedMetrics {
        inset: 3.0,
        gap: 3.0,
        height: 48.0,
        radius: 24.0,
        ..SegmentedMetrics::kit(&k)
    });

    let selected = Some(match s.time_mode {
        TimerMode::Pomodoro => 0,
        TimerMode::ShortBreak => 1,
        TimerMode::LongBreak => 2,
    });

    let duration = time::duration_seconds(s.time_mode);
    let display = time::format_time(duration);

    col()
        .key("timer-page")
        .w_full()
        .h_full()
        .fill(theme::background(dark))
        // khu vực Segmented Control
        .child(col().w_full().h(96.0).center().child(segmentedcontrol(
            dark,
            &modes,
            selected,
            width,
            metrics,
            |s: &mut State, i: usize, _tx: &mut Tx| {
                s.time_mode = match i {
                    0 => TimerMode::Pomodoro,
                    1 => TimerMode::ShortBreak,
                    2 => TimerMode::LongBreak,
                    _ => s.time_mode,
                };
            },
        )))
        // khu vực đồng hồ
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
        // khu vực nút điều khiển
        .child(col().w_full().h(96.0).center().child(timercontrols(dark)))
}
