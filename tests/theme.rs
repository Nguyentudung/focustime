#[allow(dead_code)]
#[path = "../src/ui/theme.rs"]
mod theme;

use rune::Color;

#[test]
fn dark_surfaces_have_distinct_hierarchy_and_neutral_selection() {
    assert!(theme::background(true).luminance() < theme::surface(true).luminance());
    assert!(theme::surface(true).luminance() < theme::elevated(true).luminance());
    assert!(theme::elevated(true).luminance() < theme::active_surface(true).luminance());
    assert_ne!(theme::active_surface(true), theme::primary(true));
    assert_eq!(theme::text(true), Color::WHITE);
}
