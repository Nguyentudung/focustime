# Testing and verification

All tests live in `tests/`, including focused logic checks in `tests/logic.rs`. They use deterministic clock values and temporary filesystem paths. Logic cases cover timer wake scheduling, duration changes, backward clock values, settings bounds and I/O fallback, translation missing keys, font escaping, and time formatting. Add focused cases without duplicating an existing integration assertion.

`timer.rs`, `settings.rs`, and `navigation.rs` exercise behavior across modules. `tests/database/` uses isolated temporary SQLite files for migration, lifecycle, date filters, pagination, and analytics. `font.rs`, `localization.rs`, `page_render.rs`, `responsive.rs`, and `component_layout.rs` launch the binary with Rune's headless script/tree tools to verify visible behavior, persistence, themes, and layout. `theme.rs` checks semantic colors and control contrast. These tests use the local Rune binary and OS font inventory; font availability can vary by machine.

## Generated SQLite data

`scripts/generate_test_data.py` uses only Python's standard library and the real `migrations/001_initial_schema.sql`. Presets are `empty` (0 rows), `small` (6), `weekly` (56 across five weeks), `large` (1,500 across about six months), and `edge` (18 with more interruptions). Active days deliberately leave zero-activity gaps; completed rows use their full planned duration, while interrupted rows retain partial active time. Planned lengths vary within each timer mode to reflect settings changes. Multiple modes and sessions per day are included.

From the repository root, generate or refresh the ignored development database, then launch the actual UI:

```sh
python3 scripts/generate_test_data.py --preset weekly
rune dev
```

Close the app before changing presets. Run `python3 scripts/generate_test_data.py --preset empty`, `--preset small`, or `--preset large`, then launch `rune dev` again. Debug builds read `.focustime-dev/sessions.sqlite3` by default. `FOCUSTIME_DATA_HOME` still takes precedence when explicitly set; unset it to use this two-command workflow. Release builds never select `.focustime-dev` automatically and use the platform application data directory instead. Python is a development tool, not a runtime dependency.

```sh
python3 scripts/generate_test_data.py --preset weekly --seed 23 --anchor-date 2026-12-12
python3 scripts/generate_test_data.py --preset large --database /tmp/focustime-large.sqlite3
python3 scripts/generate_test_data.py --count 500 --database /tmp/focustime-500.sqlite3
python3 scripts/generate_test_data.py --preset weekly --database /tmp/focustime-large.sqlite3 --reset --confirm-reset
python3 -m unittest discover -s tests -p 'test_*.py'
```

The seed and anchor date together reproduce row contents; the default anchor is the current local date so sample UI data stays recent. The default development file refreshes automatically after schema and integrity validation. An existing file supplied through `--database` is refused unless both reset flags are present. The generator rejects normal application data directories and symlink aliases; it also refuses a symlinked default development path. Never point a custom dataset at the normal user database.

For an additional isolated live smoke test on Linux, use a fresh temporary directory and the explicit override:

```sh
scratch=$(mktemp -d)
python3 scripts/generate_test_data.py --preset weekly --database "$scratch/focustime/sessions.sqlite3"
FOCUSTIME_DATA_HOME="$scratch" XDG_CONFIG_HOME="$scratch" rune dev
```

Inspect Overview's totals, seven bars, and mode distribution, then open History and its date filter. Repeat with Light and Dark appearance; inspect a compact window for clipping and scroll access. The generated file can be discarded with the temporary directory after testing.

## UI coverage

`tests/ui.rs` uses the pinned Rune binary's real `--script`, `--at`, `--tree`, and `--size` tooling. It checks timer mode buttons, start/pause/reset callbacks and displayed time; generated-data Overview totals, zero days, and History date/status text; the date filter in Vietnamese; large History pagination; empty states; and Settings appearance, duration, and motion persistence. Existing `tests/select_appearance.rs`, `tests/component_layout.rs`, `tests/responsive.rs`, `tests/localization.rs`, and `tests/font.rs` cover Select interaction, themed surfaces, resizing, language switching, and fonts. Each test sets temporary config and data paths and cleans up afterward. Rune's tree captures observable widget results, but pixel quality, animation, popup clipping, and live-window behavior still need visual inspection. Unused component states such as a disabled Select are not instantiated by current pages, so they are not covered by the app-level harness.

`tests/contribution_graph.rs` checks the calendar's empty and leap years, Monday-first placement, month starts, year edges, and all five intensity levels. `tests/database/overview.rs` checks yearly local-date aggregation and exclusion of breaks and other years. To inspect the actual graph, generate the weekly preset, run `rune dev`, and open Overview in both themes. Hover an active day for date, duration, and completed count; resize the window to confirm horizontal scrolling.

Run the full gate from the repository root:

```sh
cargo fmt --check
cargo check --offline
cargo test --offline
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS='-D missing_docs -D rustdoc::broken_intra_doc_links' cargo doc --no-deps
rune check
```

For a visual check, use Rune's `--snap` and `--tree` options with `--theme light|dark`, `--size`, and an optional `--script`. Set both `XDG_CONFIG_HOME` and `FOCUSTIME_DATA_HOME` to a temporary directory, so tests never touch preferences or the user database. A passing headless suite does not imply live-window or Windows/macOS runtime coverage. Keep `AGENTS.md` and `PROGRESS.md` verification status separate from implementation status.
