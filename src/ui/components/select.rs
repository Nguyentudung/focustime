//! Shared font and language Select appearance and callback wiring.

use crate::{settings::Settings, state::State, ui::theme};
use rune::{El, Shadow, TextStyle, Tx};
use rune_kit::{
    PopupRowMetrics, Select, SelectAppearance, SelectMetrics, SelectOption, State as ControlState,
};

/// State and visible choices for a FocusTime Select.
pub struct SelectProps<'a> {
    /// Stable Rune control identity.
    pub key: &'static str,
    /// Localized accessibility label.
    pub label: String,
    /// Values and display labels supplied by the caller.
    pub options: Vec<SelectOption>,
    /// Currently selected value.
    pub current: &'a str,
    /// Whether the popup is visible.
    pub open: bool,
    /// Whether the control is unavailable.
    pub disabled: bool,
}

/// FocusTime's field Select appearance; Rune Kit owns keyboard, popup, and scroll behavior.
pub fn select(
    props: SelectProps<'_>,
    dark: bool,
    settings: &Settings,
    layer: &mut Vec<El>,
    on_toggle: impl Fn(&mut State) + 'static,
    on_close: impl Fn(&mut State) + 'static,
    on_choose: impl Fn(&mut State, &str, &mut Tx) + Clone + 'static,
) -> El {
    let mut k = theme::kit(dark, settings);
    let popup = if dark {
        theme::elevated(dark).mix(theme::text(dark), 0.01)
    } else {
        theme::surface(dark)
    };
    k.c.bg_base = if dark {
        theme::elevated(dark)
    } else {
        theme::background(dark)
    };
    k.c.layer_01 = popup;
    k.c.hover = theme::text(dark).alpha(if dark { 0.08 } else { 0.055 });
    k.c.text_base = theme::text(dark);
    k.c.icon_base = theme::accent_color(settings.accent);
    k.c.icon_muted = theme::muted_text(dark);
    k.c.border_focus = theme::accent_color(settings.accent);
    k.ty.ui_compact = TextStyle::new(14.0, 400.0).lh(18.0);
    k.radius.md = 10.0;
    k.radius.sm = 8.0;
    k.metrics.select = Some(SelectMetrics {
        chevron: 13.0,
        chevron_box: 18.0,
    });
    k.metrics.popup_row = Some(PopupRowMetrics {
        height: 34.0,
        radius: 8.0,
    });
    // The app-wide Kit removes decorative elevation. Restore only a restrained
    // floating shadow and ring for this popup, leaving other controls flat.
    k.elevation.floating = vec![
        Shadow {
            spread: 0.75,
            color: theme::text(dark).alpha(if dark { 0.14 } else { 0.10 }),
            ..Shadow::default()
        },
        Shadow {
            y: 5.0,
            blur: 14.0,
            color: theme::text(false).alpha(if dark { 0.38 } else { 0.14 }),
            ..Shadow::default()
        },
    ];

    Select::options(props.key, props.options)
        .label(props.label)
        .current(Some(props.current))
        .open(props.open)
        .appearance(SelectAppearance::Field)
        .width(220.0)
        .match_trigger_width()
        .surface_fill(popup)
        .state(if props.disabled {
            ControlState::Disabled
        } else {
            ControlState::Rest
        })
        .on_toggle(on_toggle)
        .on_close(on_close)
        .on_choose(on_choose)
        .build(&k, layer)
        // The compact 28-point field is optically low beside a 15-point Settings
        // label when both are centered in a 58-point row. Bottom margin gives
        // the field a two-point upward bias without moving other row controls.
        .mb(4.0)
}
