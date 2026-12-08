use crate::state::State;
use crate::ui::theme;
use rune::{El, row};
use rune_kit::{Button, ButtonMetrics, ButtonVariant, BySize, ControlSize, Kit};

pub fn timercontrols(dark: bool) -> El {
    let mut k = Kit::neutral(dark);

    // Tùy chỉnh màu sắc
    k.c.bg_accent = theme::primary(dark);
    k.c.submit_fg = theme::text(true);
    k.c.bg_button_neutral = theme::neutral(dark);

    // Tùy chỉnh kiểu chữ
    k.ty.ui_medium = rune::TextStyle::new(18.0, 600.0);

    // Tùy chỉnh kích thước và bo góc Button
    let metrics = |height, padding_x, radius| ButtonMetrics {
        height: 48.0,
        padding_x,
        radius: 24.0,
        icon: 18.0,
    };

    k.metrics.button = Some(BySize {
        mini: metrics(48.0, 20.0, 14.0),
        small: metrics(48.0, 20.0, 14.0),
        regular: metrics(48.0, 20.0, 14.0),
        large: metrics(48.0, 20.0, 14.0),
        extra_large: metrics(48.0, 20.0, 14.0),
    });

    let start = Button::new("Start")
        .variant(ButtonVariant::Submit)
        .control_size(ControlSize::ExtraLarge)
        .on_press(|s: &mut State| {
            // TODO: Start timer
        })
        .build(&k)
        .w(128.0);

    let reset = Button::new("Reset")
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::ExtraLarge)
        .on_press(|s: &mut State| {
            // TODO: Reset timer
        })
        .build(&k)
        .w(128.0);

    row().center().gap(12.0).child(start).child(reset)
}
