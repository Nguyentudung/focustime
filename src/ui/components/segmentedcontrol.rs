//! Neutral themed Rune Kit segmented control wrapper.

use crate::state::State;
use crate::ui::theme;
use rune::{El, Tx};
use rune_kit::{SegmentedControl, SegmentedMetrics};

/// Builds a neutral segmented control with an optional selected index.
pub fn segmentedcontrol(
    dark: bool,
    items: &[&str],
    selected: Option<usize>,
    width: f32,
    metrics: Option<SegmentedMetrics>,
    settings: &crate::settings::Settings,
    on_pick: impl Fn(&mut State, usize, &mut Tx) + Clone + 'static,
) -> El {
    let mut k = theme::kit(dark, settings);

    k.c.layer_01 = theme::segmented_track(dark);
    k.c.bg_base = theme::segmented_selected(dark);

    k.metrics.segmented = Some(metrics.unwrap_or_else(|| SegmentedMetrics::kit(&k)));

    SegmentedControl::new(items, selected)
        .width(Some(width))
        .on_pick(on_pick)
        .build(&k)
}
