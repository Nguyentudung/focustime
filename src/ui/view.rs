use crate::state::{Page, State};
use crate::ui::theme;
use rune::{Cx, El, TextStyle, col, row, text};

use super::{pages::dashboard, sidebar};

pub fn view(s: &State, cx: &mut Cx<State>) -> El {
    let dark = match s.appearance {
        1 => false,
        2 => true,
        _ => cx.system_dark(),
    };
    let content = match s.navigation.page {
        Page::Dashboard | Page::Timer => dashboard::view(s, cx),
        Page::History => placeholder("History", dark),
        Page::Settings => placeholder("Settings", dark),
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

fn placeholder(title: &str, dark: bool) -> El {
    col()
        .key(title)
        .w_full()
        .h_full()
        .fill(theme::background(dark))
        .padding(32.0)
        .child(
            text(title)
                .font(TextStyle::new(28.0, 700.0))
                .color(theme::text(dark)),
        )
}
