//! Installed-font discovery and safe Rune family stack construction.

use rune::text::installed_families;

/// Rune's AppSpec::new defaults. Keep System Default identical to the original UI.
pub const DEFAULT_SANS: &str = "Inter";
/// Rune’s original monospace slot, kept when a sans family is selected.
pub const DEFAULT_MONO: &str = "ui-monospace";

/// Lists installed family names through Rune’s platform font backend.
pub fn available_families() -> Vec<String> {
    installed_families()
        .iter()
        .map(|family| family.name().to_owned())
        .collect()
}

/// Return the installed spelling of a saved name, or the system default when it is gone.
pub fn resolve_family(saved: Option<&str>, installed: &[String]) -> Option<String> {
    saved.and_then(|name| {
        installed
            .iter()
            .find(|family| family.eq_ignore_ascii_case(name))
            .cloned()
    })
}

/// Quotes an optional selected family and appends the original Inter fallback.
/// Empty selections restore the original default.
pub fn sans_stack(family: Option<&str>) -> String {
    match family.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => format!(
            "\"{}\", {DEFAULT_SANS}",
            name.replace('\\', "\\\\").replace('"', "\\\"")
        ),
        None => DEFAULT_SANS.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chosen_font_escapes_css_family_delimiters() {
        assert_eq!(sans_stack(Some("A\\B\"C")), "\"A\\\\B\\\"C\", Inter");
        assert_eq!(sans_stack(Some("  ")), DEFAULT_SANS);
    }

    #[test]
    fn saved_font_name_uses_installed_casing_or_falls_back() {
        let installed = vec!["Noto Sans".to_owned()];
        assert_eq!(
            resolve_family(Some("noto sans"), &installed),
            Some("Noto Sans".to_owned())
        );
        assert_eq!(resolve_family(Some("missing"), &installed), None);
    }
}
