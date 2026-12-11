# UI pages and components

`src/ui/view.rs` is the root Rune shell: it chooses the theme, renders the responsive sidebar, and inserts the selected page. `src/ui/theme.rs` holds semantic Light/Dark surfaces, text and accent colors, and Rune Kit customization. Ordinary controls are flat; keyboard focus remains enabled. Accent and motion settings update the kit at render time. Reuse these tokens instead of hardcoding page colors.

## Pages

- `pages/dashboard.rs`: an empty themed canvas, currently shared by Dashboard and History. `pages/history.rs` has no active view yet.
- `pages/timer.rs`: a localized mode segmented control, large countdown, and timer action controls. Its control callbacks update the logical clock and timer state; formatting comes from `utils/time.rs`.
- `pages/settings.rs`: Appearance, Timer, and Motion groups. It owns localized labels, persistence callbacks, mode-duration adjustments, and Select popup coordination. The scroll viewport keeps all rows reachable on narrow windows.

## Reusable components

- `components/page_surface.rs`: `page_surface` supplies the keyed, full-size themed page canvas. Pages add their own content and scrolling.
- `components/settings_layout.rs`: `label`, `muted`, `setting_row`, and `settings_group` provide Settings typography, 58-point rows, titled cards, and separators. Callers pass localized strings and controls; the component does not own settings state.
- `components/select.rs`: `SelectProps` and `select` apply FocusTime's flat colors to Rune Kit Select. Rune Kit retains popup, scrolling, keyboard, and selection behavior. Font and language pickers share it while supplying separate callbacks.
- `components/button.rs`: `button` maps `TypeButton` variants to Rune Kit Button colors and FocusTime metrics. `components/timercontrols.rs` composes start/pause and reset using that wrapper; timer transitions remain in `Timer` and `State`.
- `components/segmentedcontrol.rs`: `segmentedcontrol` applies neutral track and selection colors to Rune Kit SegmentedControl. Timer and Settings supply their own metrics and callbacks.

The sidebar's four navigation items share a helper inside `sidebar.rs` because the pattern is specific to that one area. Rune Kit IconButton, Slider, and Switch are used directly where their default interaction behavior suffices. Components receive a `dark` flag and settings where needed; pages resolve localized strings before passing them in. Add a new component when multiple page uses share actual layout or styling behavior, and cover visual contracts through headless integration tests in `tests/`.
