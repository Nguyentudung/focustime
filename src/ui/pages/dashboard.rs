use crate::ui::theme;
use rune::{El, col};

pub fn view(dark: bool) -> El {
    col()
        .key("empty-page")
        .w_full()
        .h_full()
        .fill(theme::background(dark))
}
