# FocusTime

FocusTime is a Rust desktop Pomodoro application built with Rune and Rune Kit. It has a focus timer, short and long breaks, a responsive sidebar, persistent local session tracking, a seven-day Overview with a current-year focus activity calendar, filtered History, and persisted appearance, language, font, timer, and motion settings.

## Develop

```sh
python3 scripts/generate_test_data.py --preset weekly
rune dev
```

The generator refreshes the ignored `.focustime-dev/sessions.sqlite3` file, which debug builds read automatically. Switch to `empty`, `small`, or `large` by rerunning the first command with that preset, then restart `rune dev`. Release builds use the operating system's application data directory and never select this development file automatically. See the [testing guide](docs/testing.md#generated-sqlite-data) for seeds, custom paths, and safety rules.

The Rune view is in `src/ui/view.rs`; shared state and the polling lifecycle are in `src/state.rs` and `src/main.rs`. SQLite work runs on a dedicated thread. Logic is exposed through `src/lib.rs` so tests use normal crate imports.

## Verify

```sh
cargo fmt --check
cargo check --offline
cargo test --offline
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --no-deps
rune check
```

The strict Rustdoc check is `RUSTDOCFLAGS='-D missing_docs -D rustdoc::broken_intra_doc_links' cargo doc --no-deps`. Rune also supports headless rendering, for example `cargo run -- --snap /tmp/focustime.png --size 1080x660 --theme dark`.

## Documentation

- [Architecture and application state](docs/architecture.md)
- [Timer](docs/timer.md), [settings](docs/settings.md), [localization](docs/localization.md), and [font management](docs/fonts.md)
- [UI components and pages](docs/ui.md)
- [Database, schema, session lifecycle, and analytics](docs/database.md)
- [Testing guide](docs/testing.md)

`AGENTS.md` and `PROGRESS.md` record development status and session history; the `docs/` files explain the current code.

## Rune pin

Rune and Rune Kit use revision `a691157d73b52354b6d4e7e8c9fb604dd6a4f895`. Update both dependencies and every `[patch.crates-io]` entry together, then run `rune check --pins-only`.
