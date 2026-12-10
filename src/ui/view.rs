use crate::state::{Page, State};
use crate::ui::theme;
use rune::{Cx, El, col, row};

use super::{
    pages::{dashboard, timer},
    sidebar,
};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.appearance {
        1 => false,
        2 => true,
        _ => cx.system_dark(),
    };
    let content = match s.navigation.page {
        Page::Dashboard | Page::History | Page::Settings => dashboard::view(dark),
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
