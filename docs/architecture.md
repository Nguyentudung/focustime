# Architecture and application state

`src/lib.rs` exposes application modules to tests and Rustdoc. `src/main.rs` owns the Rune event loop. Its `AppSpec::poll` applies a restored font once, updates the logical clock, advances a running timer, checkpoints active time, drains finished database work, and asks Rune to wake when the display or pending database reads need attention. The binary and library use the same production modules.

## Shared state

`src/state.rs` defines `State`, `Page`, `Navigation`, and `TypeButton`. `State` owns settings, the timer, available font names, Select popup flags, the last Rune clock value, navigation, the completed focus-session count, and the current database read models. `State::tick_timer` handles completed-session transitions: a focus session chooses a short break except at the configured long-break interval; either break returns to focus. `State::sync_timer_durations` updates the timer and persists settings. `State::save_settings` reports write errors in the current language. `src/session.rs` accounts for active time independently of SQLite.

`Navigation` stores the selected page and the user's expanded-sidebar preference. A narrow window can temporarily compact the sidebar without changing that preference. Page selection does not mutate the timer. `TypeButton` selects FocusTime button styling.

## UI boundary

`src/ui/view.rs` composes the shell and selects content based on `Page`. It resolves Auto appearance from Rune's system setting and compacts navigation below 740 points. `src/ui/sidebar.rs` owns its navigation item and toggle layout. Page modules render content; controls call back into `State`. Theme colors and Rune Kit customization live in `src/ui/theme.rs`. See [UI components and pages](ui.md) for the page and component inventory.

`src/ui/pages/dashboard.rs` renders the seven-day Overview from SQLite aggregates. `src/ui/pages/history.rs` renders paginated records and local-calendar filters. These pages only consume read models in `State`; SQL and connections stay in `src/database/`. `src/app.rs` remains an unused placeholder. Startup, tray, and sound integration remain pending. See [database architecture](database.md) for the worker and session lifecycle.

## Extending the application

Add state transitions to `state.rs` or a focused logic module, then compose the page in `src/ui/pages/` and route it from `ui/view.rs`. Use `ui/theme.rs` for semantic colors and existing Rune Kit controls for standard interaction behavior. Put all new tests in `tests/`. The SQLite worker never drives the timer; Rune's logical clock remains the countdown source.
