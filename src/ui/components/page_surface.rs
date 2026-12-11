//! Shared full-size canvas for application pages.

use crate::ui::theme;
use rune::{El, col};

/// Shared full-size page canvas. Page-specific content and layout stay with the page.
pub fn page_surface(key: &'static str, dark: bool) -> El {
    col()
        .key(key)
        .w_full()
        .h_full()
        .fill(theme::background(dark))
}
