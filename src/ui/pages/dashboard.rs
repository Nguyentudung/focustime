//! Empty Dashboard content shared with the pending History page.

use crate::ui::components::page_surface::page_surface;
use rune::El;

/// Renders the empty canvas currently used by Dashboard and History.
pub fn view(dark: bool) -> El {
    page_surface("empty-page", dark)
}
