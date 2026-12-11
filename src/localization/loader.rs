//! Fluent bundle construction for trusted, bundled locale resources.

use fluent_bundle::{FluentResource, concurrent::FluentBundle};

/// Concurrent Fluent bundle used for the compiled catalog.
pub type Bundle = FluentBundle<FluentResource>;

/// Builds a bundle from trusted compiled resources.
///
/// # Panics
/// Panics if the bundled locale code or resource is malformed or contains duplicate keys.
pub fn load(code: &str, source: &str) -> Bundle {
    let resource = FluentResource::try_new(source.to_owned()).expect("valid FocusTime locale file");
    let mut bundle = Bundle::new_concurrent(vec![code.parse().expect("valid locale code")]);
    bundle
        .add_resource(resource)
        .expect("unique translation keys");
    bundle.add_builtins().expect("Fluent builtins");
    bundle
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn malformed_bundled_resource_is_rejected_during_loading() {
        assert!(std::panic::catch_unwind(|| load("en-US", "broken = {")).is_err());
    }
}
