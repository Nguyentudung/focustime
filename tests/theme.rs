#[allow(dead_code)]
#[path = "../src/ui/theme.rs"]
mod theme;

#[allow(dead_code)]
#[path = "../src/settings.rs"]
mod settings;

use rune::Color;
use settings::Accent;

#[test]
fn dark_surfaces_have_distinct_hierarchy_and_neutral_selection() {
    assert!(theme::background(true).luminance() < theme::surface(true).luminance());
    assert!(theme::surface(true).luminance() < theme::elevated(true).luminance());
    assert!(theme::elevated(true).luminance() < theme::active_surface(true).luminance());
    assert_ne!(theme::active_surface(true), theme::primary(true));
    assert_eq!(theme::text(true), Color::WHITE);
}

#[test]
fn settings_semantic_colors_preserve_hierarchy_in_both_themes() {
    for dark in [false, true] {
        let card = theme::surface(dark);
        let line = theme::divider(dark);
        let ink = theme::text(dark);
        let distance = |color: Color| (color.luminance() - card.luminance()).abs();
        assert_ne!(card, theme::background(dark));
        assert!(distance(line) < distance(ink));
        assert_eq!(theme::control_surface(dark), theme::active_surface(dark));
        assert_ne!(
            theme::segmented_track(dark),
            theme::segmented_selected(dark)
        );
    }
}

#[test]
fn light_surfaces_separate_content_from_white_panels_without_changing_dark_tokens() {
    assert!(theme::background(false).luminance() + 0.07 < theme::surface(false).luminance());
    assert_eq!(theme::surface(false), Color::WHITE);
    assert_eq!(theme::elevated(false), theme::surface(false));
    assert!(theme::active_surface(false).luminance() < theme::background(false).luminance());

    assert_eq!(
        theme::background(true),
        Color::p3(24.0 / 255.0, 24.0 / 255.0, 26.0 / 255.0)
    );
    assert_eq!(
        theme::surface(true),
        Color::p3(35.0 / 255.0, 35.0 / 255.0, 35.0 / 255.0)
    );
}

#[test]
fn ordinary_kit_controls_have_no_decorative_border_or_elevation() {
    for dark in [false, true] {
        let k = theme::kit(dark, &settings::Settings::default());
        assert_eq!(k.c.border_base.a, 0.0);
        assert_eq!(k.c.border_strong.a, 0.0);
        assert!(k.elevation.knob.is_empty());
        assert!(k.elevation.button_neutral.is_empty());
    }
}

#[test]
fn all_accent_controls_have_legible_ink() {
    for accent in [
        Accent::Blue,
        Accent::Purple,
        Accent::Pink,
        Accent::Orange,
        Accent::Green,
        Accent::Gray,
    ] {
        let fill = theme::accent_color(accent).luminance();
        let ink = theme::on_accent().luminance();
        let ratio = (fill.max(ink) + 0.05) / (fill.min(ink) + 0.05);
        assert!(ratio >= 4.5, "{accent:?}: {ratio}");
    }
}
