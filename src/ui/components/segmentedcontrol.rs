use crate::state::State;
use crate::ui::theme;
use rune::{El, Tx};
use rune_kit::{Kit, SegmentedControl, SegmentedMetrics};

pub fn segmentedcontrol(
    dark: bool,
    items: &[&str],
    selected: Option<usize>,
    width: f32,
    metrics: Option<SegmentedMetrics>,
    on_pick: impl Fn(&mut State, usize, &mut Tx) + Clone + 'static,
) -> El {
    let mut k = Kit::neutral(dark);

    if dark {
        k.c.layer_01 = theme::elevated(dark);
        k.c.bg_base = theme::active_surface(dark);
    }

    k.metrics.segmented = Some(metrics.unwrap_or_else(|| SegmentedMetrics::kit(&k)));

    SegmentedControl::new(items, selected)
        .width(Some(width))
        .on_pick(on_pick)
        .build(&k)
}
