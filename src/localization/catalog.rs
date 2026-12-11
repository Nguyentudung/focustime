//! Compile-time registration of English and Vietnamese Fluent resources.

use crate::settings::Locale;

/// Add compiled locale files here; the loader and resolver are locale-independent.
pub const RESOURCES: &[(Locale, &str)] = &[
    (Locale::English, include_str!("../../locales/en-US.ftl")),
    (Locale::Vietnamese, include_str!("../../locales/vi-VN.ftl")),
];
