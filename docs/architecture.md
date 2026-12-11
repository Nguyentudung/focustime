# Architecture and application state

`src/lib.rs` exposes application modules to tests and Rustdoc. `src/main.rs` owns the Rune event loop. Its `AppSpec::poll` applies a restored font once, updates the logical clock, advances a running timer, and asks Rune to wake when the displayed second will change. The binary and library use the same production modules.

## Shared state

`src/state.rs` defines `State`, `Page`, `Navigation`, and `TypeButton`. `State` owns settings, the timer, available font names, Select popup flags, the last Rune clock value, navigation, and the completed focus-session count. `State::tick_timer` handles completed-session transitions: a focus session chooses a short break except at the configured long-break interval; either break returns to focus. `State::sync_timer_durations` updates the timer and persists settings. `State::save_settings` reports write errors in the current language.

`Navigation` stores the selected page and the user's expanded-sidebar preference. A narrow window can temporarily compact the sidebar without changing that preference. Page selection does not mutate the timer. `TypeButton` selects FocusTime button styling.

## UI boundary

`src/ui/view.rs` composes the shell and selects content based on `Page`. It resolves Auto appearance from Rune's system setting and compacts navigation below 740 points. `src/ui/sidebar.rs` owns its navigation item and toggle layout. Page modules render content; controls call back into `State`. Theme colors and Rune Kit customization live in `src/ui/theme.rs`. See [UI components and pages](ui.md) for the page and component inventory.

Dashboard and History currently share the empty Dashboard view. `src/ui/pages/history.rs` and `src/app.rs` are unused placeholders, not active implementations. Statistics, History content, startup, tray, and sound integration remain pending.

## Extending the application

Add state transitions to `state.rs` or a focused logic module, then compose the page in `src/ui/pages/` and route it from `ui/view.rs`. Use `ui/theme.rs` for semantic colors and existing Rune Kit controls for standard interaction behavior. Add source-local unit tests for logic and `tests/` integration tests for rendering, persistence, or cross-module behavior. No separate worker drives the timer.
