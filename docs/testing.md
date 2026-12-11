# Testing and verification

Unit tests live in `#[cfg(test)]` modules beside logic in `src/`. They use deterministic clock values and temporary filesystem paths. Current unit cases cover timer wake scheduling, duration changes, backward clock values, settings bounds and I/O fallback, translation missing keys, font escaping, and time formatting. Add source-local tests for pure logic and edge cases without duplicating an existing integration assertion.

Integration tests live in `tests/` and import the `focustime` library directly. `timer.rs`, `settings.rs`, and `navigation.rs` exercise behavior across modules. `font.rs`, `localization.rs`, `page_render.rs`, `responsive.rs`, and `component_layout.rs` launch the binary with Rune's headless script/tree tools to verify visible behavior, persistence, themes, and layout. `theme.rs` checks semantic colors and control contrast. These tests use the local Rune binary and OS font inventory; font availability can vary by machine.

Run the full gate from the repository root:

```sh
cargo fmt --check
cargo check --offline
cargo test --offline
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS='-D missing_docs -D rustdoc::broken_intra_doc_links' cargo doc --no-deps
rune check
```

For a visual check, use Rune's `--snap` and `--tree` options with `--theme light|dark`, `--size`, and an optional `--script`. Run headless scripts under a temporary `XDG_CONFIG_HOME` to avoid modifying the user's preferences. A passing headless suite does not imply live-window or Windows/macOS runtime coverage. Keep `AGENTS.md` and `PROGRESS.md` verification status separate from implementation status.
