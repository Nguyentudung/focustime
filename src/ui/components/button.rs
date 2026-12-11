//! FocusTime button styling over Rune Kit Button.

use crate::state::{State, TypeButton};
use crate::ui::theme;
use rune::{El, Tx};
use rune_kit::{Button, ButtonMetrics, ButtonVariant, BySize, ControlSize};

/// Builds a themed Rune Kit button with FocusTime variants and metrics.
pub fn button(
    dark: bool,
    content: &str,
    button_type: TypeButton,
    width: f32,
    metrics: Option<ButtonMetrics>,
    settings: &crate::settings::Settings,
    on_press: impl Fn(&mut State, &mut Tx) + Clone + 'static,
) -> El {
    let mut k = theme::kit(dark, settings);

    // Chọn variant và tùy chỉnh màu sắc
    let variant = match button_type {
        // Primary
        TypeButton::Default => {
            k.c.bg_icon_button_contrast = theme::accent_color(settings.accent);
            k.c.submit_fg = theme::on_accent();

            ButtonVariant::Submit
        }

        // Outline
        TypeButton::Outline => {
            k.c.text_base = theme::accent_color(settings.accent);

            ButtonVariant::Outline
        }

        // Secondary
        TypeButton::Secondary => {
            k.c.bg_button_neutral = theme::secondary(dark);
            k.c.text_base = theme::text(dark);

            ButtonVariant::Neutral
        }

        // Ghost
        TypeButton::Ghost => {
            k.c.text_base = theme::accent_color(settings.accent);

            ButtonVariant::Ghost
        }

        // Destructive
        TypeButton::Destructive => {
            k.c.bg_icon_button_contrast = theme::destructive(dark);
            k.c.submit_fg = theme::text(true);

            ButtonVariant::Submit
        }
    };

    // Typography
    k.ty.ui_medium = rune::TextStyle::new(18.0, 600.0);

    // Metrics
    let m = metrics.unwrap_or(ButtonMetrics {
        height: 48.0,
        padding_x: 20.0,
        radius: 24.0,
        icon: 18.0,
    });

    let make_metrics = || ButtonMetrics {
        height: m.height,
        padding_x: m.padding_x,
        radius: m.radius,
        icon: m.icon,
    };

    k.metrics.button = Some(BySize {
        mini: make_metrics(),
        small: make_metrics(),
        regular: make_metrics(),
        large: make_metrics(),
        extra_large: make_metrics(),
    });

    // Build button
    Button::new(content)
        .variant(variant)
        .control_size(ControlSize::ExtraLarge)
        .on_press_tx(on_press)
        .build(&k)
        .w(width)
}
