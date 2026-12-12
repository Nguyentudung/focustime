//! Root shell that selects the visible page and responsive sidebar.

use crate::state::{Page, State};
use crate::ui::theme;
use rune::{Cx, El, col, row};

use super::{
    pages::{dashboard, history, settings, timer},
    sidebar,
};

// Preserve about 524 points for the Settings rows beside the expanded 216-point sidebar.
const COMPACT_SIDEBAR_BELOW: f32 = 740.0;

/// Selects the active page, system or explicit theme, and responsive sidebar.
pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let (window_width, _) = cx.window_size();
    let compact_sidebar = window_width < COMPACT_SIDEBAR_BELOW;
    let dark = match s.settings.appearance {
        crate::settings::Appearance::Light => false,
        crate::settings::Appearance::Dark => true,
        _ => cx.system_dark(),
    };
    let content = match s.navigation.page {
        Page::Dashboard => dashboard::view(s, dark, compact_sidebar),
        Page::History => history::view(s, dark, compact_sidebar),
        Page::Settings => settings::view(s, dark),
        Page::Timer => timer::view(s, cx),
    };
    row()
        .key("app-shell")
        .w_full()
        .h_full()
        .fill(theme::background(dark))
        .child(sidebar::view(s, dark, compact_sidebar))
        .child(
            col()
                .key("main-content")
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .child(content),
        )
}
