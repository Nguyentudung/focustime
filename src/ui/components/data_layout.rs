//! Shared, theme-aware data cards for Overview and History.

use crate::ui::theme;
use rune::{El, TextStyle, col, text};

/// Reusable metric card for both data pages.
pub fn metric_card(label: String, value: String, dark: bool) -> El {
    col()
        .grow(1.0)
        .min_w(0.0)
        .h(94.0)
        .padding(16.0)
        .gap(8.0)
        .radius(18.0)
        .fill(theme::surface(dark))
        .child(
            text(label)
                .font(TextStyle::new(12.0, 500.0))
                .color(theme::muted_text(dark))
                .truncate(),
        )
        .child(
            text(value)
                .font(TextStyle::new(22.0, 700.0))
                .color(theme::text(dark))
                .truncate(),
        )
}

/// Surface used by charts and grouped session lists.
pub fn content_card(content: El, dark: bool) -> El {
    col()
        .w_full()
        .min_w(0.0)
        .padding(18.0)
        .radius(18.0)
        .fill(theme::surface(dark))
        .child(content)
}
