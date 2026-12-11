# Settings and persistence

`src/settings.rs` defines `Settings`, `Appearance`, `Accent`, and `Locale`. Defaults are Auto appearance, Blue accent, English, System Default font, 25/5/15-minute modes, a long break every four completed focus sessions, 1.00× motion speed, and Reduce motion off.

`Settings::path` uses `XDG_CONFIG_HOME` or `HOME/.config` on non-Windows systems. On Windows it prefers `XDG_CONFIG_HOME`, then `APPDATA`, then `USERPROFILE/AppData/Roaming`. The file is `focustime/settings.conf` below that base. `load` and `load_from` return defaults when the path or file is unavailable. `parse` reads recognized `key=value` lines; invalid numeric values keep the current value (initially the default), and later valid occurrences take precedence. Durations, interval, and animation speed have bounds. Unknown locale codes fall back to English.

`save` and `save_to` return I/O errors to callers. `save_to` writes a sibling `.tmp` file and renames it over the destination. On Windows it first removes an existing destination because rename cannot replace it there; replacement is therefore not atomic on Windows. `State::save_settings` handles errors by printing a localized message. The UI applies appearance, accent, font, language, and motion changes immediately. Duration edits affect a stopped timer on reset or the next session.

The Settings page is in `src/ui/pages/settings.rs`; its layout components are described in [UI components and pages](ui.md). Source-local tests cover bounds, invalid and non-finite numbers, missing files, and write errors. `tests/settings.rs` checks disk round trips and the configured break sequence. Add new stored fields to defaults, parser, serializer, UI, and both kinds of tests together.
