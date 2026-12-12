//! FocusTime's state, persistence, localization, timer, and Rune UI modules.
//!
//! The desktop binary owns the Rune event loop. This library exposes the same
//! application modules to integration tests and rustdoc without including source
//! files through test-only paths.

#![forbid(unsafe_code)]
#![warn(missing_docs, rustdoc::broken_intra_doc_links)]

/// SQLite persistence and read models.
pub mod database;
/// Installed font discovery and family selection.
pub mod font;
/// Fluent translation catalog and lookup.
pub mod localization;
/// Active-time accounting and session event production.
pub mod session;
/// Persisted application preferences.
pub mod settings;
/// Shared application and navigation state.
pub mod state;
/// Pomodoro countdown transitions.
pub mod timer;
/// Rune views and shared visual components.
pub mod ui;
/// General formatting helpers.
pub mod utils;
