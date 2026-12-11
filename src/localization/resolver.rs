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

pub fn text(locale: Locale, key: &str) -> String {
    text_with(locale, key, None)
}

pub fn text_with(locale: Locale, key: &str, args: Option<&FluentArgs<'_>>) -> String {
    let current = bundle(locale);
    let source = current
        .get_message(key)
        .and_then(|message| message.value())
        .map(|value| (current, value));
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

pub fn format_count(locale: Locale, key: &str, count: u32) -> String {
    let mut args = FluentArgs::new();
    args.set("count", count as i64);
    text_with(locale, key, Some(&args))
}

pub fn format_speed(locale: Locale, speed: f32) -> String {
    let number = format!("{speed:.2}").replace('.', &locale.decimal_separator().to_string());
    let mut args = FluentArgs::new();
    args.set("value", number);
    text_with(locale, "animation-speed-value", Some(&args))
}
