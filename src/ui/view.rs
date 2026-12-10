use crate::state::{Page, State};
use crate::ui::theme;
use rune::{Cx, El, col, row};

use super::{
    pages::{dashboard, settings, timer},
    sidebar,
};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.settings.appearance {
        crate::settings::Appearance::Light => false,
        crate::settings::Appearance::Dark => true,
        _ => cx.system_dark(),
    };
    let content = match s.navigation.page {
        Page::Dashboard | Page::History => dashboard::view(dark),
        Page::Settings => settings::view(s, dark),
        Page::Timer => timer::view(s, cx),
    };
    row()
        .key("app-shell")
        .w_full()
        .h_full()
        .fill(theme::background(dark))
        .child(sidebar::view(s, dark))
        .child(
            col()
                .key("main-content")
                .grow(1.0)
                .min_w(0.0)
                .h_full()
                .child(content),
        )
}
