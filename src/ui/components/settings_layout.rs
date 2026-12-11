//! Titled Settings cards and consistent row typography.

use crate::ui::theme;
use rune::{El, TextStyle, col, el, row, text};

/// Renders the primary text style used by Settings rows.
pub fn label(value: impl Into<String>, dark: bool) -> El {
    text(value)
        .font(TextStyle::new(15.0, 450.0))
        .color(theme::text(dark))
}

/// Renders secondary text used alongside Settings controls.
pub fn muted(value: impl Into<String>, dark: bool) -> El {
    text(value)
        .font(TextStyle::new(12.0, 400.0))
        .color(theme::muted_text(dark))
}

/// Places a label and control in the standard Settings row geometry.
pub fn setting_row(name: String, control: El, dark: bool) -> El {
    row()
        .w_full()
        .h(58.0)
        .center_y()
        .gap(16.0)
        .child(label(name, dark).grow(1.0))
        .child(control)
}

/// A titled Settings card with a separator between each content row.
pub fn settings_group(name: String, rows: Vec<El>, dark: bool) -> El {
    let mut card = col().w_full();
    for (index, content) in rows.into_iter().enumerate() {
        if index > 0 {
            card = card.child(el().w_full().h(1.0).fill(theme::divider(dark)));
        }
        card = card.child(content);
    }
    col()
        .w_full()
        .gap(10.0)
        .child(
            text(name)
                .font(TextStyle::new(15.0, 650.0))
                .color(theme::muted_text(dark))
                .pl(14.0),
        )
        .child(card.radius(18.0).fill(theme::surface(dark)).px(20.0))
}
