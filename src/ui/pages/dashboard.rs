use crate::state::State;
use crate::ui::theme;
use rune::{Cx, El, Tx, col};
use rune_kit::{Kit, SegmentedControl, SegmentedMetrics};

const APPEARANCES: [&str; 3] = ["Auto", "Light", "Dark"];

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.appearance {
        0 => cx.system_dark(),
        1 => false,
        2 => true,
        _ => cx.system_dark(),
    };

    // let t = tok::theme(dark);
    let mut k = Kit::neutral(dark);

    k.metrics.segmented = Some(SegmentedMetrics {
        inset: 3.0,
        gap: 3.0,
        height: 48.0,
        radius: 24.0,
        ..SegmentedMetrics::kit(&k)
    });

    let appearance = SegmentedControl::new(&APPEARANCES, Some(s.appearance))
        .width(Some(256.0))
        .on_pick(|s: &mut State, i: usize, _tx: &mut Tx| {
            s.appearance = i;
        })
        .build(&k);

    col()
        .w_full()
        .h_full()
        .center()
        .fill(theme::background(dark))
        .child(appearance)
}
