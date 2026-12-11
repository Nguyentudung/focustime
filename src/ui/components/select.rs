//! Shared font and language Select appearance and callback wiring.

use crate::{settings::Settings, state::State, ui::theme};
use rune::{El, Tx};
use rune_kit::{Select, SelectAppearance, SelectOption, State as ControlState};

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

/// FocusTime's flat Select appearance, with Rune Kit retaining keyboard, popup, and scroll behavior.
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
    k.c.bg_base = theme::segmented_track(dark);
    k.c.layer_01 = theme::segmented_track(dark);
    k.c.hover = theme::control_surface(dark);
    k.c.text_base = theme::text(dark);
    k.c.icon_base = theme::accent_color(settings.accent);
    k.c.icon_muted = theme::muted_text(dark);

    Select::options(props.key, props.options)
        .label(props.label)
        .current(Some(props.current))
        .open(props.open)
        .appearance(SelectAppearance::Field)
        .width(220.0)
        .menu_width(280.0)
        .state(if props.disabled {
            ControlState::Disabled
        } else {
            ControlState::Rest
        })
        .on_toggle(on_toggle)
        .on_close(on_close)
        .on_choose(on_choose)
        .build(&k, layer)
}
