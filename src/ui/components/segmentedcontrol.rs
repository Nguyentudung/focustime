use crate::state::State;
use rune::{El, Tx};
use rune_kit::{Kit, SegmentedControl, SegmentedMetrics};

pub fn segmentedcontrol(
    s: &State,
    dark: bool,
    appearances: &[&str],
    width: f32,
    metrics: Option<SegmentedMetrics>,
) -> El {
    let mut k = Kit::neutral(dark);

    k.metrics.segmented = Some(metrics.unwrap_or_else(|| SegmentedMetrics::kit(&k)));

    SegmentedControl::new(appearances, Some(s.appearance))
        .width(Some(width))
        .on_pick(|s: &mut State, i: usize, _tx: &mut Tx| {
            s.appearance = i;
        })
        .build(&k)
}
