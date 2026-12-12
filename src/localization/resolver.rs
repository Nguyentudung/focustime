//! Lazy translation lookup with English and key-name fallback.

use std::{collections::HashMap, sync::LazyLock};

use fluent_bundle::FluentArgs;

use super::{
    catalog,
    loader::{self, Bundle},
};
use crate::settings::Locale;

static BUNDLES: LazyLock<HashMap<Locale, Bundle>> = LazyLock::new(|| {
    catalog::RESOURCES
        .iter()
        .map(|(locale, source)| (*locale, loader::load(locale.code(), source)))
        .collect()
});

fn bundle(locale: Locale) -> &'static Bundle {
    BUNDLES
        .get(&locale)
        .or_else(|| BUNDLES.get(&Locale::English))
        .expect("English locale is registered")
}

/// Looks up a Fluent message without arguments.
pub fn text(locale: Locale, key: &str) -> String {
    text_with(locale, key, None)
}

/// Looks up and formats a message; falls back to English and then the key itself.
pub fn text_with(locale: Locale, key: &str, args: Option<&FluentArgs<'_>>) -> String {
    let current = bundle(locale);
    let source = current
        .get_message(key)
        .and_then(|message| message.value())
        .map(|value| (current, value));
    // A missing translation uses English; a missing key in both catalogs is
    // returned verbatim so the UI exposes the resource gap.
    let source = source.or_else(|| {
        let english = bundle(Locale::English);
        english
            .get_message(key)
            .and_then(|message| message.value())
            .map(|value| (english, value))
    });
    let Some((bundle, value)) = source else {
        return key.to_owned();
    };
    let mut errors = Vec::new();
    bundle.format_pattern(value, args, &mut errors).into_owned()
}

/// Formats a plural-aware count using the supplied Fluent message key.
pub fn format_count(locale: Locale, key: &str, count: u32) -> String {
    let mut args = FluentArgs::new();
    args.set("count", count as i64);
    text_with(locale, key, Some(&args))
}

/// Formats the motion multiplier with the locale’s decimal separator.
pub fn format_speed(locale: Locale, speed: f32) -> String {
    let number = format!("{speed:.2}").replace('.', &locale.decimal_separator().to_string());
    let mut args = FluentArgs::new();
    args.set("value", number);
    text_with(locale, "animation-speed-value", Some(&args))
}

/// Formats an analytics duration using localized hour, minute, or second units.
pub fn format_duration(locale: Locale, seconds: u64) -> String {
    let mut args = FluentArgs::new();
    if seconds >= 3600 {
        args.set("hours", (seconds / 3600) as i64);
        args.set("minutes", ((seconds % 3600) / 60) as i64);
        text_with(locale, "duration-hours-minutes", Some(&args))
    } else if seconds >= 60 {
        args.set("minutes", (seconds / 60) as i64);
        text_with(locale, "duration-minutes", Some(&args))
    } else {
        args.set("seconds", seconds as i64);
        text_with(locale, "duration-seconds", Some(&args))
    }
}
