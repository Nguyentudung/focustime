//! Fluent catalog access for the supported UI locales.

mod catalog;
mod loader;
mod resolver;

pub use resolver::{format_count, format_duration, format_speed, text, text_with};
