//! Semantic colors and Rune Kit styling for Light and Dark appearances.

use crate::settings::Accent;
use rune::Color;
use rune_kit::Kit;

/// Maps a selected accent to its color token.
pub fn accent_color(accent: Accent) -> Color {
    let (r, g, b) = match accent {
        Accent::Blue => (66, 145, 245),
        Accent::Purple => (169, 112, 232),
        Accent::Pink => (234, 79, 150),
        Accent::Orange => (249, 143, 47),
        Accent::Green => (53, 182, 112),
        Accent::Gray => (142, 145, 152),
    };
    Color::p3(r as f32 / 255.0, g as f32 / 255.0, b as f32 / 255.0)
}

/// Ink on a filled accent control. The dark text token stays legible on all six swatches.
pub fn on_accent() -> Color {
    text(false)
}

/// Configures Rune Kit colors, borders, and motion from current settings.
pub fn kit(dark: bool, settings: &crate::settings::Settings) -> Kit {
    let mut k = Kit::neutral(dark);
    k.c.bg_accent = accent_color(settings.accent);
    // Keep ordinary controls flat; keyboard focus still uses the kit's focus token.
    k.c.border_base = Color::TRANSPARENT;
    k.c.border_strong = Color::TRANSPARENT;
    k.c.border_weak = Color::TRANSPARENT;
    k.c.border_hover = Color::TRANSPARENT;
    k.c.border_muted = Color::TRANSPARENT;
    k.elevation = Default::default();
    if !dark {
        // With rims and shadows removed, the light slider thumb and off switch
        // need distinct neutral fills to remain visible on white cards.
        k.c.knob = control_surface(false);
        k.c.layer_04 = control_surface(false).mix(text(false), 0.15);
    }
    let factor = if settings.reduce_motion {
        0.1
    } else {
        1.0 / settings.animation_speed
    };
    k.motion.control.duration *= factor;
    k.motion.overlay.duration *= factor;
    k.motion.disclosure.duration *= factor;
    k
}

/// Returns the main page background.
pub fn background(dark: bool) -> Color {
    if dark {
        // #18181A
        Color::p3(24.0 / 255.0, 24.0 / 255.0, 26.0 / 255.0)
    } else {
        // #F4F4F6 — soft grouped background behind white sidebar and cards.
        Color::p3(244.0 / 255.0, 244.0 / 255.0, 246.0 / 255.0)
    }
}

/// Returns the sidebar and Settings card surface.
pub fn surface(dark: bool) -> Color {
    if dark {
        // #232323
        Color::p3(35.0 / 255.0, 35.0 / 255.0, 35.0 / 255.0)
    } else {
        // #FFFFFF
        Color::WHITE
    }
}

/// Returns the raised neutral surface.
pub fn elevated(dark: bool) -> Color {
    if dark {
        // #28272A
        Color::p3(40.0 / 255.0, 39.0 / 255.0, 42.0 / 255.0)
    } else {
        surface(false)
    }
}

/// Returns a subtle line color on card surfaces.
pub fn divider(dark: bool) -> Color {
    surface(dark).mix(text(dark), if dark { 0.055 } else { 0.04 })
}

/// Returns secondary text color.
pub fn muted_text(dark: bool) -> Color {
    outline(dark)
}

/// Returns the neutral control fill.
pub fn control_surface(dark: bool) -> Color {
    active_surface(dark)
}

/// Returns the segmented control track fill.
pub fn segmented_track(dark: bool) -> Color {
    if dark {
        elevated(dark)
    } else {
        control_surface(dark)
    }
}

/// Returns the selected segment fill.
pub fn segmented_selected(dark: bool) -> Color {
    if dark {
        control_surface(dark)
    } else {
        surface(dark)
    }
}

/// Returns the selected navigation and neutral-control fill.
pub fn active_surface(dark: bool) -> Color {
    if dark {
        // #404044
        Color::p3(64.0 / 255.0, 64.0 / 255.0, 68.0 / 255.0)
    } else {
        Color::p3(228.0 / 255.0, 228.0 / 255.0, 231.0 / 255.0)
    }
}

/// Returns primary text color.
pub fn text(dark: bool) -> Color {
    if dark {
        // #FFFFFF
        Color::WHITE
    } else {
        // #18181B
        Color::p3(24.0 / 255.0, 24.0 / 255.0, 27.0 / 255.0)
    }
}

/// Returns the default blue accent color.
pub fn primary(_dark: bool) -> Color {
    accent_color(Accent::Blue)
}

/// Returns the neutral secondary action fill.
pub fn secondary(dark: bool) -> Color {
    active_surface(dark)
}

/// Returns the medium-contrast outline and muted ink color.
pub fn outline(dark: bool) -> Color {
    if dark {
        // #A1A1AA
        Color::p3(161.0 / 255.0, 161.0 / 255.0, 170.0 / 255.0)
    } else {
        // #71717A
        Color::p3(113.0 / 255.0, 113.0 / 255.0, 122.0 / 255.0)
    }
}

/// Returns the destructive action fill.
pub fn destructive(dark: bool) -> Color {
    if dark {
        // #EF4444
        Color::p3(239.0 / 255.0, 68.0 / 255.0, 68.0 / 255.0)
    } else {
        // #DC2626
        Color::p3(220.0 / 255.0, 38.0 / 255.0, 38.0 / 255.0)
    }
}

/// Returns the neutral secondary action fill.
pub fn neutral(dark: bool) -> Color {
    secondary(dark)
}
