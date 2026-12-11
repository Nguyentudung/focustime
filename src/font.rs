use rune::text::installed_families;

/// Rune's AppSpec::new defaults. Keep System Default identical to the original UI.
pub const DEFAULT_SANS: &str = "Inter";
pub const DEFAULT_MONO: &str = "ui-monospace";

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

pub fn sans_stack(family: Option<&str>) -> String {
    match family.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => format!(
            "\"{}\", {DEFAULT_SANS}",
            name.replace('\\', "\\\\").replace('"', "\\\"")
        ),
        None => DEFAULT_SANS.to_owned(),
    }
}
