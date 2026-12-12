# UI pages and components

`src/ui/view.rs` is the root Rune shell: it chooses the theme, renders the responsive sidebar, and inserts the selected page. `src/ui/theme.rs` holds semantic Light/Dark surfaces, text and accent colors, and Rune Kit customization. Ordinary controls are flat; keyboard focus remains enabled. Accent and motion settings update the kit at render time. Reuse these tokens instead of hardcoding page colors.

## Pages

- `pages/dashboard.rs`: seven-day Overview with SQLite summary cards, daily activity bars, a current-year contribution calendar, and mode distribution. It consumes a read model and renders no SQL.
- `pages/history.rs`: locally filtered, date-grouped session list with summary cards and 100-entry incremental loading. Its date-range picker reuses the shared Select.
- `pages/timer.rs`: a localized mode segmented control, large countdown, and timer action controls. Its control callbacks update the logical clock and timer state; formatting comes from `utils/time.rs`.
- `pages/settings.rs`: Appearance, Timer, and Motion groups. It owns localized labels, persistence callbacks, mode-duration adjustments, and Select popup coordination. The scroll viewport keeps all rows reachable on narrow windows.

## Reusable components

- `components/page_surface.rs`: `page_surface` supplies the keyed, full-size themed page canvas. Pages add their own content and scrolling.
- `components/data_layout.rs`: shared metric and content card treatments used by Overview and History. Callers supply localized labels and data. Pages start with useful content rather than repeating their sidebar titles.
- `components/contribution_graph.rs`: constructs a Monday-first calendar from the yearly read model and renders its weekday/month grid, five accent-based intensity levels, built-in Rune hover help, and horizontal scrolling. Missing dates become zero-level cells in memory. Thresholds are centralized at 1 second, 30 minutes, 1 hour, and 2 hours. The component owns presentation only; Overview's database module supplies the real daily totals and completed counts. Extend it by changing the threshold constants or localized month and tooltip messages, then run `tests/contribution_graph.rs`, database tests, and headless Light/Dark captures.
- `components/settings_layout.rs`: `label`, `muted`, `setting_row`, and `settings_group` provide Settings typography, 58-point rows, titled cards, and separators. Callers pass localized strings and controls; the component does not own settings state.
- `components/select.rs`: `SelectProps` and `select` apply a compact field, themed floating popup, subtle ring and shadow, 34-point option rows, and a restrained accent checkmark to Rune Kit Select. A small bottom layout margin gives the compact field a two-point optical lift in the centered Settings row. The popup measures and matches the laid-out trigger width, aligning both horizontal edges as the layout changes. Rune Kit retains viewport fitting, option truncation, scrolling, keyboard, dismissal, and selection behavior. Font and language pickers share it while supplying separate callbacks.
- `components/button.rs`: `button` maps `TypeButton` variants to Rune Kit Button colors and FocusTime metrics. `components/timercontrols.rs` composes start/pause and reset using that wrapper; timer transitions remain in `Timer` and `State`.
- `components/segmentedcontrol.rs`: `segmentedcontrol` applies neutral track and selection colors to Rune Kit SegmentedControl. Timer and Settings supply their own metrics and callbacks.

The sidebar's four navigation items share a helper inside `sidebar.rs` because the pattern is specific to that one area. Rune Kit IconButton, Slider, and Switch are used directly where their default interaction behavior suffices. Components receive a `dark` flag and settings where needed; pages resolve localized strings before passing them in. Add a new component when multiple page uses share actual layout or styling behavior, and cover visual contracts through headless integration tests in `tests/`.

Linux headless captures: [Light Language](screenshots/select-light-language.png), [Dark Language](screenshots/select-dark-language.png), [Light Font](screenshots/select-light-font-family.png), [Dark Font](screenshots/select-dark-font-family.png), and a [compact long font label](screenshots/select-dark-font-long-label.png). These show matched popup and trigger widths; `tests/select_appearance.rs` also checks compact 600×500 geometry and resizing while the popup is open in both themes.
