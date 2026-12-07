use crate::ui::theme;
use crate::{state::State, ui::components::segmentedcontrol::segmentedcontrol};
use rune::{Cx, El, col};
use rune_kit::{Kit, SegmentedMetrics};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let appearances = ["Pomodoro", "Short break", "Long break"];

    let dark = match s.appearance {
        0 => cx.system_dark(),
        1 => false,
        2 => true,
        _ => cx.system_dark(),
    };

    // let t = tok::theme(dark);
    let k = Kit::neutral(dark);

    let width = 328.0;

    let metrics = Some(SegmentedMetrics {
        inset: 3.0,
        gap: 3.0,
        height: 48.0,
        radius: 24.0,
        ..SegmentedMetrics::kit(&k)
    });

    // let appearance = SegmentedControl::new(&appearances, Some(s.appearance))
    //     .width(Some(256.0))
    //     .on_pick(|s: &mut State, i: usize, _tx: &mut Tx| {
    //         s.appearance = i;
    //     })
    //     .build(&k);

    col()
        .w_full()
        .h_full()
        .center()
        .fill(theme::background(dark))
        .child(segmentedcontrol(s, dark, &appearances, width, metrics))
}
