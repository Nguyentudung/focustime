# FocusTime – Development Progress

> This document records the actual development state of FocusTime across working sessions.
>
> All AI agents must keep this document accurate and up to date.

---

# 1. Project Information

- **Project:** FocusTime
- **Language:** Rust
- **UI Framework:** Rune
- **Development Tooling:** Rune CLI, Cargo
- **Current Phase:** Release asset publishing workflow repair
- **Overall Status:** In Progress

# 2. Completed Features

| Feature | Status | Test Status | Notes |
|---|---|---|---|
| Pomodoro Timer UI | Implemented | Verified | Rendered only on Timer page; initial 25:00 inspected |
| Timer Controls | Implemented | Verified | Start, Pause, Resume, Reset use Rune logical clock |
| Timer Mode Selection | Implemented | Verified | 25 / 5 / 15 minutes; mode changes reset and stop |
| Sidebar Navigation | Implemented | Verified | Expanded/collapsed layout, page transitions, and timer mode retention inspected in Rune window on Xvfb |
| Neutral Dark Theme and Navigation Styling | Implemented | Verified | Dark surface hierarchy and outlined/solid navigation states inspected in Rune window on Xvfb |
| Sidebar Toggle Size and Alignment | Implemented | Verified | Expanded/collapsed toggle inspected in Rune window; collapsed glyph and nav glyph centers measured at 31.5 px |
| Functional Countdown and Page Separation | Implemented | Verified in tests and runtime | Timer owns controls; Overview and History have separate database-backed content |
| Settings Appearance and Timer | Implemented | Verified | Light/Dark, six accent choices, persisted durations and long-break interval; headless render and scripted interactions |
| Settings Motion | Implemented | Verified in headless interaction | Slider adjusts Rune Kit control motion; Reduce motion shortens control transitions |
| Settings Theme Refinement | Implemented | Verified | Central semantic surfaces and neutral controls; current borderless treatment supersedes the earlier outlined treatment |
| Borderless Settings Surfaces | Implemented | Verified | Appearance, General, Timer, and Motion cards match Sidebar pixels in Light and Dark; six accents inspected |
| Responsive Shell and Settings Switch | Implemented | Verified | Auto-compact sidebar below 740 points; centered Settings cards, scrollable content, Regular Rune Kit switch; headless checks at four sizes in both themes |
| Light Theme Surface Depth | Implemented | Verified | Shared main background changed to soft off-white; white sidebar and cards, neutral controls, and unchanged Dark surfaces inspected headlessly |
| System Font Selection | Implemented | Verified on Linux; source-reviewed for Windows/macOS | Rune enumerates installed families; Settings Select applies the chosen family live, persists it, and falls back to System Default when missing. No new dependency or app font asset. |
| Reusable Settings Select | Implemented | Verified headlessly in Light and Dark | Rune Kit Select with shared semantic theme colors; font and language pickers use it. |
| Select Visual Refinement | Implemented | Verified headlessly on Linux | Shared trigger and floating popup styling; both pickers inspected in Light/Dark, with compact geometry and keyboard/dismissal tests. |
| Select Popup Width Alignment | Implemented | Verified headlessly on Linux | Font and Language popups match their measured triggers in Light/Dark, at compact and wide sizes and after an open-popup resize; long font labels truncate. |
| Select Trigger Vertical Alignment | Implemented | Verified headlessly on Linux | Shared field margin raises Font and Language triggers two points relative to their row labels; Light/Dark and normal/compact layouts inspected. |
| English/Vietnamese Localization | Implemented | Verified headlessly on Linux | Fluent resources, live language switching, persistence, invalid-locale fallback, translated active UI strings. |
| Original Typography Restoration | Implemented | Verified headlessly on Linux | System Default uses Rune's original Inter/ui-monospace slots; selected OS fonts change the family without changing text style metrics. |
| Reusable UI Layout Components | Implemented | Verified in tests and headless renders | Shared page canvas and Settings group/row composition; all four pages inspected in Light/Dark and English/Vietnamese. |
| Documentation and Logic Tests | Implemented | Verified on Linux | Library target, Rustdoc and contributor guides, focused logic tests in `tests/`; original integration coverage retained. |
| SQLite Session Storage | Implemented | Verified on Linux | Transactional migration, background worker, active-time checkpoints, crash recovery, and idempotent finalization; isolated database and app-level tests. |
| History Page | Implemented | Verified on Linux | Local-calendar filters, completed/interrupt/break entries, full-range summary, and 100-row pagination; Light/Dark and compact renders inspected. |
| Overview Page | Implemented | Verified on Linux | Seven-day SQLite focus summaries, zero-filled daily bars, and mode distribution; headless and live Xvfb window inspected. |
| Yearly Focus Activity Calendar | Implemented | Verified headlessly on Linux | Monday-first current-year grid, five accent intensity levels, localized hover details, and compact horizontal scrolling; real SQLite contributions inspected in Light/Dark and Vietnamese. |
| Test Data Generator | Implemented | Verified on Linux | Standard-library Python CLI, five presets, varied planned/actual durations, and safe refresh of the ignored development database. Custom paths retain confirmed reset and production-path refusal. |
| Development Database Workflow | Implemented | Verified on Linux | Debug `rune dev` opens `.focustime-dev/sessions.sqlite3` by default; release path remains the platform user directory. Live process file descriptors and generated-data page trees were checked. |
| UI Test Expansion | Implemented | Verified on Linux | Rune headless tests for timer controls, generated-data Overview/History, date filter, pagination, empty states, and Settings persistence. |
| Cross-Platform CI and Release Workflows | Implemented; asset fix pending live verification | All four v0.1.0 native jobs and artifact uploads succeeded; v0.1.0 Release has no package assets | Tag pushes and explicit manual tag runs build four targets. Publish creates or reuses the release, uploads six packages with clobber, and verifies them through the API. Local workflow validation passed; live republishing remains unverified. |
| Product README and Linux Benchmark | Implemented | Local screenshots, links, Linux measurements, and Rust checks verified; Windows/macOS measurements unavailable | Platform and download status appear above screenshots. The CI badge honestly shows pending publication; fresh/repeat startup, 30-second CPU/RSS, and SQLite results are documented. |
| Application Logo Packaging | Implemented | Linux package and X11 app ID inspected; Windows/macOS native icon display pending | Existing PNG/ICO retained. Linux desktop entry and Rune window icon configured; Windows ICO compiled as executable resource and Rune PNG used for windows; macOS ICNS generated in package script. |
| General Integrations | Pending | Not verified | Startup, tray and sounds require platform/audio integration; unused General Settings section removed. |

> Implementation status and verification status must be tracked separately. Never mark a feature as fully verified without actual test results.

# 3. Current Task

- **Feature:** v0.1.0 release asset publishing
- **Status:** Local workflow fix implemented; existing release still missing packages
- **Description:** Run 49061091237 completed all four builds and publish, but the public v0.1.0 Release API listed zero package assets. The release predated the publish job. The local workflow now accepts a required manual version tag, checks out that tag for validation and native builds, creates or reuses its release, always uploads six packages with clobber, and verifies six nonempty assets. The fix must be published before a manual recovery run; this session did not modify the live release.

# 4. Pending Features

- [x] Application navigation system.
- [x] Collapsible sidebar.
- [x] Overview integration with application shell and SQLite analytics.
- [x] Functional Pomodoro timer on Timer page.
- [x] Seven-day Overview statistics.
- [x] Filtered, paginated History page.
- [x] Settings page appearance, timer, and motion controls.
- [x] System font selection in Settings.
- [x] Reusable Select and English/Vietnamese localization.
- [ ] General startup, tray and sound integrations.

# 5. Testing Status

| Test Category | Status | Notes |
|---|---|---|
| Focused Logic Tests | Passed | The 10 earlier source-local tests were retained under `tests/logic.rs`; no tests remain in `src/`. |
| Cargo Test Targets | Passed | 63 tests, including 3 calendar presentation tests and 1 yearly database aggregate test; prior checks remain. |
| Python Generator Tests | Passed | 5 standard-library tests cover presets, reproducibility, explicit reset, unsafe paths, and automatic development-file refresh without touching user data. |
| Cargo Check | Passed | Offline check completed without warnings. |
| Rune Check | Passed | Pins agree; Cargo check passed. |
| Rune Headless and Live | Verified on Linux | Generated weekly data rendered the contribution graph in Light/Dark and Vietnamese. Hover help showed date, duration, and completed count; compact horizontal scroll moved 324 points. Earlier live `rune dev` and page inspections retained. Windows/macOS runtime not driven. |
| Release Cargo Check | Passed | `cargo check --release --offline` compiled the platform user-path branch. |
| Cargo Clippy | Passed | `--all-targets --all-features -- -D warnings`; no lint suppressions added. |
| Rustdoc | Passed | `cargo doc --no-deps` with missing-doc and broken-intra-doc-link warnings denied. |
| Workflow Syntax | Passed locally | `actionlint` validated the updated release workflow and the other two workflows; native packaging scripts were previously checked. |
| v0.1.0 Release Assets | Missing | Public GitHub API lists zero uploaded release assets; the page's “2 assets” are source archives. Four run artifacts exist, all native jobs succeeded, and the publish job succeeded. Public job logs and artifact ZIP contents require authentication. |
| Linux Release Package | Passed locally | Release binary and `.deb` built at version 0.0.6; package listing contained only executable, desktop entry, icon, and license. Release UI opened under isolated X11/Xvfb after unsetting Wayland selection. |
| README and Benchmark | Verified locally | Six screenshot paths and all four badge images rendered in a Markdown preview; release v0.0.6 has zero assets. Ten fresh/repeat startup pairs, 30-second CPU/RSS windows with 60 samples each, and 1,000-run SQL medians checked. True cold OS-cache startup and database initialization remain unmeasured. |
| Windows and macOS Packages | Configured, not run | Native GitHub-hosted runners must execute these packaging scripts. Optional Apple signing/notarization needs real secrets to verify. |

# 6. Known Issues

- No verified issues recorded yet.

# 7. Git Checkpoint

- **Last user-approved commit:** Not recorded.
- **Current working tree:** Existing application and documentation work plus a local release workflow fix and release-guide update. No commit or push.
- **Agent commits:** Prohibited without explicit user approval.
- **Agent pushes:** Prohibited without explicit user approval.

# 8. Session History

## Session 0 – Initial Project Setup

- Reviewed the existing project structure.
- Established the agent development rules.
- Created the initial progress tracking document.

## Session 1 – Collapsible Sidebar Navigation

- Inspected project structure, current timer rendering, pinned Rune/Rune Kit revision `a691157d73b52354b6d4e7e8c9fb604dd6a4f895`, Rune CLI, and installed sidebar/split APIs.
- Added a reusable left navigation shell with a 216-point expanded sidebar and 64-point collapsed sidebar. Existing SVGs supply the navigation and toggle icons; Rune's one-color rendering keeps them visible in the dark theme.
- Added enum-based page selection separate from sidebar expansion. Dashboard and Timer retain the existing timer view; History and Settings show title-only placeholders. Navigation does not mutate timer mode.
- Added unit and Cargo-discovered integration tests. `cargo fmt --check`, `cargo check`, `cargo test`, and `rune check` all pass.
- Launched `rune dev`, then visually inspected expanded and collapsed states, History selection through a collapse/expand cycle, Timer and Settings transitions, content resizing, and Short Break mode retained after leaving and returning to Timer.
- Remaining limitation: existing Start/Reset controls are placeholders; History and Settings content is intentionally not implemented. No new navigation issue observed.

## Session 2 – Neutral Dark Theme and Navigation Styling

- Inspected both progress files, the current theme functions, Rune Kit segmented control palette usage, and SVG rendering through `Icon::svg` and one-color tinting.
- Set the dark application background to `#18181A`, sidebar surface to `#232323`, elevated control surface to `#28272A`, and active surface to `#404044`. Dark text remains white and the primary action token remains purple.
- Applied neutral elevated and active surfaces to the timer mode segmented control. Reset retains its secondary action styling; Start remains purple.
- Switched inactive navigation icons to outlined assets and active navigation icons to paired solid assets. Active text and icons are white, the label is semibold, and the selected background is neutral gray. Inactive labels are regular weight.
- Added a theme unit test for distinct dark surface luminance and neutral selection. `cargo fmt --check`, `cargo check`, `cargo test` (3 unit tests and 3 tests in the integration target), and `rune check` passed. Existing unused-code warnings remain.
- Launched `rune dev` on Xvfb and inspected expanded and collapsed sidebars, Dashboard and Timer selection, the distinct backgrounds, segmented control surfaces, and the purple Start button. Sampled rendered pixels: main `(24,24,26)`, sidebar `(35,35,35)`, active navigation `(64,64,68)`.
- Remaining limitations: Start/Reset behavior and History/Settings content remain outside this visual task. No new visual or navigation issue observed.

## Session 3 – Sidebar Toggle Size and Alignment

- Inspected the existing panel-left SVG and Rune Kit `IconButton` metrics. The regular button previously used a 16-point glyph in a 24-point square, while navigation used 20-point glyphs in 44-point rows.
- Changed only the sidebar-local regular icon-button metrics to a 20-point glyph in a 44-point button. Kept the existing SVG, sidebar widths, colors, navigation spacing, and behavior.
- Removed the collapsed header's growing spacer so the toggle centers in the same full-width content area as the centered navigation rows. The expanded title remains in its original position and the toggle remains the header's trailing control.
- Keyed the changing header children to prevent Rune's unkeyed-sibling warning when toggling.
- `cargo fmt --check`, `cargo check`, `cargo test` (3 unit tests and 3 tests in the integration target), and `rune check` passed. Existing unused-code warnings remain.
- Launched `rune dev` on Xvfb, visually inspected expanded and collapsed states, and toggled both directions. In the collapsed screenshot, the toggle and all four nav glyphs had the same measured horizontal center at 31.5 pixels. No header identity warning appeared after the key fix.
- Remaining limitation: the existing Start/Reset behavior and History/Settings content are still outside this task. No new toggle issue observed.

## Session 4 – Functional Pomodoro Timer

- Read both progress documents and inspected the pinned Rune source. Used `AppSpec::poll`, `Tx::clock`, and `Tx::wake_at` for scheduled updates. Timer state stores a logical clock start time and remaining seconds, so delayed redraws do not add countdown drift. No worker or parallel timer process is created.
- Added `src/timer.rs` for typed mode state and transitions: start, pause, resume, reset, mode selection, zero completion, and clamped remaining time. At zero, Start begins a fresh session of the current mode. Changed Long Break from the existing 20 minutes to the requested 15 minutes.
- Moved the timer interface into `src/ui/pages/timer.rs`. `src/ui/pages/dashboard.rs` now renders an empty main area; History and Settings use that same empty placeholder. Existing shell, sidebar, typography, colors, and controls remain.
- Modified `src/main.rs`, `src/state.rs`, `src/ui/components/button.rs`, `src/ui/components/timercontrols.rs`, `src/ui/pages/dashboard.rs`, `src/ui/pages/mod.rs`, `src/ui/pages/timer.rs`, `src/ui/view.rs`, `src/utils/time.rs`, and `tests/navigation.rs`; added `src/timer.rs` and `tests/page_render.rs`.
- `cargo fmt --check`, `cargo check`, `cargo test` (7 unit, 8 navigation target including included module tests, 1 page render integration), and `rune check` passed. Existing unused-code warnings remain.
- Launched `rune dev --mode restart --no-interactive` on Xvfb. Inspected a Rune headless screenshot showing the existing dark layout, segmented control, 25:00 display, purple Start, and neutral Reset. Headless tree confirmed Dashboard has only an empty main content node and Timer contains the controls. Scripted virtual-clock clicks demonstrated countdown, Pause, Reset, switching to 05:00 and 15:00, and navigation away and back. Deterministic tests cover Resume and completion at zero. A full 25-minute real-time runtime completion was not observed, and the Xvfb window was not directly driven.
- Remaining limitations: no notifications, automatic transitions, persistence, History, or Settings, as requested. No new verified issue recorded.

## Session 5 – Timer Architecture and Test Organization

- Reviewed the complete original `src/timer.rs`: it owned FocusTime mode selection, 25/5/15-minute defaults, remaining time, start/pause/reset/completion transitions, and wake deadlines. It used numeric logical clock inputs and contained no UI or Rune dependency; it imported `TimerMode` from `state.rs`, while `state.rs` held a `Timer`.
- Kept `timer.rs` at the source root because its mode durations and transitions are application-specific business logic, not a general-purpose utility. Moved `TimerMode` into `timer.rs` to make the dependency one-way (`state` depends on `timer`), with no behavior change. `src/utils/time.rs` remains a general formatting helper. No further module split was needed.
- Moved all seven inline tests from `src/state.rs`, `src/timer.rs`, and `src/ui/theme.rs` into `tests/navigation.rs`, `tests/timer.rs`, and `tests/theme.rs`. Retained the two existing navigation integration checks and `tests/page_render.rs`. Added `tests/common/mod.rs` for shared source-module imports. Tests use controlled clock values without sleeps; no test annotation or inline test module remains under `src/`.
- Modified `AGENTS.md`, `PROGRESS.md`, `src/state.rs`, `src/timer.rs`, `src/ui/pages/timer.rs`, `src/ui/theme.rs`, and `tests/navigation.rs`; created `tests/common/mod.rs`, `tests/theme.rs`, and `tests/timer.rs`. No file was moved into `utils/`.
- `cargo fmt --check`, `cargo check`, `cargo test`, and `rune check` passed. Cargo discovered and ran four test targets under `tests/`: navigation 4, page render 1, theme 1, timer 4 (10 total); binary unit target ran 0. Existing unused-code warnings remain. This architecture-only task did not rerun the GUI; the page render test executed the app headlessly.
- Remaining limitations: tests access production modules through shared `#[path]` imports because this binary crate does not expose a library target. No timer UI or behavior was changed.

## Session 6 – Settings

- Inspected current state, theme, timer, navigation, pinned Rune Kit controls, and the supplied design image. Used existing segmented control, Switch and Slider; made section cards and color choices with Rune elements.
- Added typed persisted settings in `src/settings.rs` with safe parsing, bounded values, and an atomic rename write to the user config directory. Defaults: Auto, Blue, 25/5/15 minutes, interval 4, motion 1.00×, Reduce motion off.
- Settings page has centered title, Appearance, General, Timer and Motion sections, card surfaces, row dividers, six accent swatches, duration controls, slider and switch. Appearance and accent update immediately across application controls; timer durations apply on reset or to the next session. Completed focus sessions choose short break except every configured long-break interval; break completion returns to focus, awaiting Start.
- General section explicitly shows startup, tray and sounds as unavailable because this build has no supporting integrations; no nonfunctional toggle was added.
- `cargo fmt`, `cargo check`, `cargo test` (13 tests), and `rune check` passed. Existing unused-code warnings remain. Added settings persistence, bounds and interval tests under `tests/`.
- Rendered Settings in Dark and Light with Rune headless tooling. Scripted selection of Light, Purple, 26-minute focus and Reduce motion, then confirmed persisted file and fresh-process reload. Live window was not driven. Animation speed slider was visually inspected but not dragged in the headless script.
- Remaining: implement platform-specific launch-at-login and tray APIs, audio playback, and fuller motion policy across all app elements. No verified Settings defect recorded.

## Session 7 – Settings Theme Refinement

- Inspected `src/ui/theme.rs`, Rune Kit segmented-control color tokens, and the shell, sidebar, Timer, and Settings consumers before editing.
- Kept established background, surface, elevated, active, text, and outline roles. Added theme-level border and divider colors derived by mixing elevated surface with text; added semantic muted text, neutral control surface, segmented track/selection, and accent ink helpers. Removed local hardcoded Settings border/divider colors.
- Segmented controls now use the same neutral track and selected surface roles in both themes, with a restrained accent outline on selection. Duration buttons remain neutral. The filled Timer action uses the existing dark text token on every accent for legibility; the default `primary` role now agrees with the default Blue accent.
- `cargo check`, `cargo test` (15 tests), and `cargo fmt --check` passed. New theme tests cover semantic hierarchy in both themes and ink contrast across all six accents. Existing unused-code warnings remain.
- Inspected headless Settings screenshots for Blue, Purple, Pink, Orange, Green, and Gray in Light and Dark; inspected Timer with all six accents, and Dashboard and Timer in both themes. Compared Auto surface pixels against explicit Light/Dark and found matches. No layout or readability regression observed. Live window not driven.

## Session 8 – Borderless Settings Surfaces

- Reused `theme::surface(dark)`, the exact Sidebar fill, for all four Settings cards. Kept the main content background unchanged. Removed card `.border` and the selected accent swatch ring; a check mark inside the selected filled swatch now indicates selection.
- Set Rune Kit decorative border colors transparent and cleared elevation shadows in the shared `theme::kit`; selected segmented controls remain distinguishable by neutral fill, while switches and sliders retain the accent. Kept the keyboard focus token for accessibility. Neutral duration controls retain their own fill.
- Derived subtle divider color from the shared surface and text roles. Adjusted the Light slider knob and off switch to distinct neutral fills after the no-border render showed them too faint.
- `cargo check`, `cargo test` (16 tests), and `cargo fmt --check` passed. New theme test checks decorative Rune Kit borders and elevation are disabled. Existing unused-code warnings remain.
- Inspected headless Settings renders in Light and Dark for all six accent colors and Timer renders in both themes. Pixel sampling found Sidebar, Appearance, General, Timer, and Motion fills exactly equal in each theme: `(35,35,35)` Dark and `(255,255,255)` Light; main area remained `(24,24,26)` and `(250,250,250)`. No ordinary card border or outline observed. Live window not driven.

## Session 9 – Responsive Layout and Settings Switch

- Inspected Rune `Cx::window_size`, layout constraints, scroll APIs and the existing Rune Kit `Switch`. The prior switch used Rune Kit's Mini size. Changed it to `ControlSize::Regular` (54×24) while retaining `Switch::flat`, semantic off/on colors and state callback. A scripted click in Dark and Light showed the current accent on the enabled track, a neutral off track, contrasting thumb and persisted `reduce_motion=true`.
- The shell derives a compact navigation state from window width below 740 points, leaving about 524 points beside the 216-point expanded sidebar. The narrow sidebar is 64 points with four accessible icon destinations; the header toggle is omitted while auto-compact. The user's expanded preference remains intact when the window widens.
- Centered the existing max-width Settings column in its scroll viewport and keyed that viewport for scripted scroll verification. The page keeps its section structure and settings behavior. Timer, Dashboard and History layouts needed no production changes after checking their behavior at the target sizes.
- Rendered Settings and Timer at 1280×800, 1024×768, 800×600 and 600×500 in both Light and Dark. Dashboard and History trees were checked at the same sizes and themes. No horizontal overflow nodes were found. At 600×500, scrolling revealed all Timer rows, slider and switch with no overlap. A scripted 1280×800→600×500→1280×800 resize changed sidebar/main widths from 216/1064 to 64/536 and back.
- Added `tests/responsive.rs` under the root `tests/` directory to verify compact/wide sidebar widths, main width, nav access, Switch role size and visibility after scrolling. `cargo check`, `cargo test` (17 tests) and `cargo fmt --check` passed. Existing unused-code warnings remain.
- Remaining limitation: Dashboard and History still have empty main content by design, so this session verifies their shell and navigation layout rather than page-specific content. Live window was not driven; tests and visual inspection used Rune headless tooling.

## Session 10 – Light Theme Surface Hierarchy

- Inspected the shared theme functions and their consumers in the shell, Sidebar, Dashboard, Timer and Settings. The supplied reference measured Light main `(250,250,250)` and white Sidebar/cards, leaving only a five-value separation.
- Changed only `theme::background(false)` to the soft neutral `#F4F4F6` (`244,244,246`). Existing `surface(false)` remains white for Sidebar and Settings cards; `active_surface(false)` and Rune Kit neutral controls remain unchanged. Dashboard, History, Timer and Settings inherit the new main background through their existing theme calls. No layout, behavior or Dark token changed.
- Added a theme integration test for Light surface hierarchy and exact Dark background/sidebar tokens. `cargo fmt --check`, `cargo check`, `cargo test` (18 tests) and `rune check` passed; existing unused-code warnings remain.
- Inspected headless Light Settings renders at 1280×800 and 800×600, and Light Timer and Dashboard at 1280×800. A Dark Settings render provided a regression sample. Pixel samples confirmed Light main `(244,244,246)`, Sidebar/cards `(255,255,255)`, neutral controls `(228,228,232)`, and unchanged Dark main `(24,24,26)`, Sidebar/cards `(35,35,35)`, active control `(64,64,68)`. Live window was not driven.

## Session 11 – System Font Selection

- Inspected the current Settings persistence, shell and Rune source at pinned revision `a691157d73b52354b6d4e7e8c9fb604dd6a4f895`. Rune re-exports `installed_families()` through `rune::text`; its implementations query fontconfig on Linux, DirectWrite on Windows, and CoreText on macOS. `Tx::set_font_families` updates windows, overlays and text measurements. Fontique resolves `system-ui` to the platform UI family, and Rune's text system provides installed-font fallback for missing glyphs.
- Added `src/font.rs` for the system UI stack, installed names, saved-name validation and CSS family-list quoting. Added a Rune Kit `Select` in Appearance, preserving the existing card and theme styling. Choice changes call `Tx::set_font_families` for immediate app-wide preview; startup `poll` applies a restored choice. Mono remains `ui-monospace`. Added `font_family` to the existing settings file and APPDATA/USERPROFILE config-path handling on Windows, with explicit `XDG_CONFIG_HOME` still taking priority; Windows replaces an existing settings file before rename because `std::fs::rename` cannot overwrite it there. No dependency or app font file added.
- Added four tests under `tests/font.rs` for Rune enumeration, missing-family fallback and CSS stack construction, Vietnamese glyph shaping with the system stack, and headless picker interaction plus restart. Extended the settings disk round-trip test. `cargo check`, `cargo test` (22 tests), `cargo fmt --check`, and `rune check` passed; existing unused-code warnings remain.
- Headless Linux interaction selected a font, confirmed the Sidebar resolved to it immediately, saved and restored it, verified Timer text used it, then confirmed a removed font displayed System Default. Inspected Light and Dark Settings renders at 1080×660 and an open picker at 600×500; the picker stayed inside the window. No Windows/macOS runtime or live-window test was performed. Actual Unicode coverage remains dependent on fonts installed by the OS; Windows settings replacement is functional but not atomic.

## Session 12 – Settings Select and Localization

- Inspected the current Settings page, theme tokens, state/persistence and all active UI strings. Verified the pinned Rune Kit Select supports popup scrolling, option selection, disabled state, keyboard handling, truncation and transition behavior. Added `src/ui/components/select.rs` as a reusable FocusTime wrapper around that component using existing semantic theme colors. Replaced the font picker and added a language picker. Removed the unused General Settings section without changing Timer or Motion behavior.
- Added `fluent-bundle` 0.16, locale files `locales/en-US.ftl` and `locales/vi-VN.ftl`, and `src/localization/` with a separate compiled-resource catalog, loader and resolver. Active navigation, Timer, Settings, accessibility labels, and settings-save error text use stable keys. English is the default and missing messages fall back to English. Fluent handles variables and English plural forms; the speed display uses a comma for Vietnamese. Product name remains FocusTime.
- Added `Locale` to persisted settings with safe invalid-code fallback. A selection updates all rendered UI immediately, saves to the existing settings file, and restores at startup. New locale registration requires a locale file, enum value/code/label/decimal separator and catalog entry; loader/resolver algorithms and UI components need no changes.
- Added `tests/localization.rs` to check both resource sets, plural/variable output, fresh English, live Vietnamese selection in Light/Dark, persistence across processes and invalid-locale fallback. Extended settings persistence tests. `cargo fmt --check`, `cargo check --offline`, `cargo test --offline` (25 passed), and `rune check` passed; existing unused-code warnings and test-module import warnings remain.
- Inspected the open Select at 800×600 and compact Vietnamese Settings at 600×500 in Light and Dark. Selected option, readable labels and card layout were visible; the full responsive suite passed. Headless visual runs used Linux; live window and Windows/macOS runtime were not tested. Dashboard and History remain intentionally empty. No new verified issue recorded.

## Session 13 – Typography Regression Fix

- Compared the current font path with the pre-font-selection `src/main.rs` and pinned Rune source. `AppSpec::new` originally uses `("Inter", "ui-monospace")`; the font feature replaced that with `("system-ui, sans-serif", "ui-monospace")` and reapplied it in startup polling. On this Linux machine Rune resolved the new default to DejaVu Sans, altering glyph shapes and measured widths across the UI. Headless tree samples showed unchanged size, weight, line height and tracking, so the regression was a family substitution rather than text scaling or a Select style change.
- Restored Rune's original font configuration by leaving `AppSpec::new` defaults in place and avoiding a startup font override for System Default. A selected installed family still uses `Tx::set_font_families`, with Inter as its fallback; returning to System Default explicitly restores Rune's original sans/mono slots. Missing saved families resolve to System Default before rendering. No font files or dependencies added.
- Extended `tests/font.rs` to compare configured defaults with `TextSystem::default`, check the default rendered family, confirm that a selected font preserves text style metrics, and verify live reset and missing-family fallback. `cargo check --offline`, `cargo test --offline` (25 passed) and `cargo fmt --check` passed; existing unused-code and test-module import warnings remain.
- Inspected headless Sidebar, Settings, font dropdown and Timer screenshots in Light/Dark and English/Vietnamese. Every inspected text style resolved to Inter under System Default; Vietnamese diacritics and Timer numerals rendered clearly. The Sidebar title changed from DejaVu Sans width 107.55 to Inter width 94.48 points at the same 18-point size, 700 weight, 22.5-point line height and zero tracking. Live window and Windows/macOS runtime were not tested.

## Session 14 – Reusable UI Layout Components

- Reviewed every active page, Sidebar, shared components, theme tokens and Rune Kit control usage. Repeated page canvases and Settings section title/card/row/divider composition were the useful extraction points. Sidebar navigation already had one reusable local item helper; Rune Kit already supplies button, icon button, segmented, Select, Slider and Switch behavior.
- Added `page_surface` for the full-size themed page canvas, used by Dashboard, History (through the shared empty Dashboard view), Timer and Settings. Added `settings_layout` with themed label, muted text, row and group composition. Settings now describes three groups as lists of content rows; group dividers are inserted centrally. Locale-specific labels and control callbacks stay in the Settings page.
- Settings page shrank from 440 to 385 lines (55 lines, about 12.5%). No new dependency, theme token, visual metric, persistence format or timer state change.
- Added `tests/component_layout.rs` to check all page surfaces in both themes and the Settings groups/controls. The full Cargo suite passed 26 tests; `cargo fmt --check`, `cargo check --offline` and `rune check` passed. Existing unused-code and test import warnings remain.
- Rendered Dashboard, History, Timer and Settings at 1080×660 in Light/Dark and English/Vietnamese (16 captures). Inspected a visual montage and verified the existing sidebar, page fills, timer display and controls, Settings cards and translated text. Existing font, locale, responsive, settings and timer interaction tests passed. Live window and Windows/macOS runtime were not driven.

## Session 15 – Documentation and Testing Improvement

- Inventoried all source modules, component wrappers, pages, theme roles, and integration tests. Read the official Rust API Guidelines, Reference, Book, Rustdoc, and Clippy references before editing.
- Added `src/lib.rs` so tests and Rustdoc use normal crate imports while `src/main.rs` retains the Rune event loop. Existing 26 integration tests were retained and switched away from `#[path]` source inclusion; obsolete `tests/common/mod.rs` was removed.
- Isolated `tests/page_render.rs` from the user's saved config after a full-suite run encountered Vietnamese button labels while asserting English. Both headless commands now use the test's temporary config directory; no assertion or production behavior was weakened.
- Added 10 focused `#[cfg(test)]` tests beside timer, settings, font, localization loader/resolver, and time formatting logic. They cover wake deadlines, duration edits, backward clock values, value boundaries, missing files and write errors, malformed bundled resources, missing translation keys, CSS font escaping, saved-name fallback, and long time formatting.
- Documented public types, fields, functions, modules, and behavioral constraints with Rustdoc; added comments for logical-clock polling, timer wake scheduling, and translation fallback. Added `docs/architecture.md`, `timer.md`, `settings.md`, `localization.md`, `fonts.md`, `ui.md`, and `testing.md`; updated README links and commands.
- `cargo fmt --check`, `cargo check --offline`, `cargo test --offline` (36 passed), `cargo clippy --all-targets --all-features -- -D warnings`, `cargo doc --no-deps` with missing-doc and broken-link lints denied, and `rune check` passed. Current Light/Dark Timer and Settings screenshots were pixel-identical to the prior UI-refactor captures. No live-window or Windows/macOS runtime test was performed this session.

## Session 16 – Select Visual Refinement

- Inspected the shared Select wrapper, its two Settings call sites, theme configuration, and pinned Rune Kit Select, popup, metrics, and interaction source. Retained Rune Kit's popup fitting, scrolling, keyboard navigation, selection, and dismissal.
- Refined the shared wrapper with a compact 14-point text style, balanced chevron, consistent radii, a themed floating popup, subtle ring and shadow, 34-point option rows, restrained hover fill, and accent checkmark. The popup has a 260-point minimum width and follows the trigger's trailing edge; no page-specific styling or dependency was added.
- Added `tests/select_appearance.rs` for both pickers' compact popup geometry in Light/Dark and for keyboard selection, persistence, Escape, and outside-click dismissal. Saved open Language and Font screenshots for both themes under `docs/screenshots/` and documented the component in `docs/ui.md`.
- `cargo fmt --check`, `cargo check --offline`, `cargo test --offline` (38 passed), `cargo clippy --all-targets --all-features -- -D warnings`, and `rune check` passed. Headless renders at 1080×660 and compact 600×500 were inspected on Linux. Live window and Windows/macOS runtime were not tested.

## Session 17 – Select Popup Width Alignment

- Reinspected FocusTime's shared Select wrapper and pinned Rune Kit `Select`/`MenuWidth` implementation. `match_trigger_width()` reads the laid-out trigger and responds to resize; the wrapper's 260-point `menu_min_width` floor caused the mismatch.
- Removed only that floor. Rune Kit continues to own trailing-edge placement, viewport fitting, scrolling, truncated option labels, keyboard navigation, outside-click dismissal, and Escape handling.
- Extended `tests/select_appearance.rs` to assert exact popup and trigger width and both horizontal edges for Font and Language in Light/Dark at 600×500, 1080×660, and after resizing an open 1080×660 popup to 600×500. Existing interaction tests stayed intact. Inspected a long installed font label truncated within the compact popup, refreshed the four open-dropdown screenshots, and saved a long-label capture in `docs/screenshots/`.
- `cargo fmt --check`, `cargo check --offline`, `cargo test --offline` (38 passed), strict Clippy, and `rune check` passed. Live window and Windows/macOS runtime were not driven.

## Session 18 – Select Trigger Vertical Alignment

- Inspected the shared Settings row and pinned Rune Kit Field Select layout. Rune geometrically centered each 28-point trigger within its 58-point row: the measured Font/Language trigger and 15-point label centers matched exactly. The remaining issue was optical balance between the compact field surface and the larger label, not a broken row alignment rule.
- Added a 4-point bottom layout margin to the shared Select trigger. Rune's centered row distributes the margin around the field, lifting its visible center by 2 points. Trigger dimensions, popup width matching, rows, and unrelated controls are unchanged.
- Extended `tests/select_appearance.rs` to assert both triggers retain 28-point height and sit exactly two points above their labels across Light/Dark, 1080×660, 600×500, and open-popup resize cases. Inspected Settings in all four Light/Dark and normal/compact combinations.
- `cargo fmt --check`, `cargo check --offline`, `cargo test --offline` (38 passed), and `rune check` passed. Live window and Windows/macOS runtime were not driven.

## Session 19 – SQLite Sessions, History, and Overview

- Inspected the existing timer, state, navigation, UI components, settings persistence, Fluent catalog, Rune/Rune Kit APIs, and Cargo dependencies before changing architecture. Added `rusqlite` with bundled SQLite and `chrono`; no network service or charting dependency.
- Added numbered transactional migration SQL and parameterized query files. `src/database/` isolates connection, local-calendar bounds, History/Overview read models, and a background worker. Ordinary data goes to the OS application data directory. UI reads are asynchronous and History loads 100 records at a time.
- Added `src/session.rs` for active-time accounting independent of the countdown and database. Start, pause, resume, completion, reset, mode change, and shutdown enqueue idempotent writes. Empty initial rows are discarded or pruned after abrupt termination. Focus aggregates exclude breaks and count only naturally completed Pomodoros as completed sessions.
- Replaced the empty Dashboard and History placeholders with themed, responsive Overview and History pages using shared data cards. Overview shows seven local calendar days and mode distribution; History groups real sessions by local start date and supports Today, This Week, This Month, and All Time. Added English/Vietnamese Fluent messages.
- Moved the 10 previous source-local checks into `tests/logic.rs` to meet the current all-tests-in-`tests/` convention. Added 14 database and app-level tests for migration, initialization failure, empty/invalid data, idempotence, pause accounting, natural completion, calendar filters, pagination, and focus/break aggregates. Existing tests were retained.
- Headless screenshots of both pages were inspected in Light/Dark and English/Vietnamese, including compact History and an open date filter. A live `rune dev` Xvfb window displayed the populated Overview. Headless timer scripts wrote an interrupted nine-second active session across a pause and one completed 60-second session into isolated databases. Cargo, Clippy, Rustdoc, and Rune validation results are recorded above.
- Remaining limitation: Windows/macOS runtime was not available for direct verification. Sessions crossing midnight are attributed to their start date; this is documented in `docs/database.md`.

## Session 20 – Content-First Page Layout

- Inspected Overview, Timer, History, Settings, and the shared `data_layout::page_intro` helper. Overview and History repeated their sidebar names and added generic descriptions; Settings repeated its sidebar name above useful sections. Timer already began with its mode selector.
- Removed those page introductions and the now-unused helper and Fluent keys. History retains its functional date-range Select at the top; Settings retains Appearance, Timer, and Motion group headings. Kept 25-point top padding so the first content aligns consistently.
- Inspected all four pages at 1080×660 in Light and Dark. Rendered Overview, History, and Settings at 600×500 in both themes; the compact trees reported no horizontal overflow or layout warnings. The full 52-test suite passed, including existing timer, database, Settings, and Select checks. No persistence or timer logic changed.

## Session 21 – Test Data Generator and UI Testing

- Inspected schema v1, SQL query layout, UI components/pages, existing test targets, and the pinned Rune binary's script/tree/snapshot capabilities. Added a standard-library `scripts/generate_test_data.py` with empty, small, weekly, large, and edge presets; custom counts, seeds, anchor dates, varied planned/actual durations, and test database paths. Existing files require `--reset --confirm-reset`; schema and integrity are checked before deletion or insertion, and normal application data paths are refused.
- Added four Python generator tests for all presets, deterministic rows, reset confirmation, and production/unverified database rejection. Manually generated and checked all presets plus a 500-row override against SQLite schema v1.
- Added six Rust UI integration tests in `tests/ui.rs` using isolated config/data directories and Rune's real headless interaction tree. They cover timer mode selection and control callbacks, countdown pause/reset, empty pages, generated Overview/History data, zero days, Vietnamese date filtering, 1,500-row History pagination, and Settings appearance/duration/motion persistence. Existing Select, theme, responsive, localization, database, and app tests remain.
- Ran `rune dev` on Xvfb with a generated weekly database and inspected populated Overview and History windows. Updated README and testing/database guides with generator usage, test commands, and visual-test limits. Full verification results are listed above.

## Session 22 – Generated Data in `rune dev`

- Traced startup through `State::new_app`, the database worker, `connection::user_path`, and the Rune CLI. The generator's old temporary output was disconnected from `rune dev`; development launches otherwise selected the real user database.
- Debug builds now select ignored project-local `.focustime-dev/sessions.sqlite3` by default. Release builds retain the platform application data path. The explicit `FOCUSTIME_DATA_HOME` override still takes precedence for isolated tests and portable runs. The generator refreshes this verified development file by default, rejects a symlinked default path, and still requires `--reset --confirm-reset` for existing custom paths.
- Added a Python test that switches the default file through weekly, empty, small, and large datasets while asserting a separate user database is untouched. Added a Rust integration check for the debug path. Updated README and database/testing guides with the exact generate-then-launch commands and release behavior.
- Ran five Python tests and 59 Rust tests, `cargo fmt --check`, `cargo check --offline`, `cargo check --release --offline`, strict Clippy, and `rune check`. Generated weekly data with the exact CLI command, confirmed populated Overview/History headless trees from the default file, and observed a live `rune dev` process on Xvfb holding that same SQLite file open. The app was stopped afterward. Windows/macOS runtime was not driven.

## Session 23 – Yearly Focus Activity Calendar

- Inspected Overview's seven-day read model, worker, local date boundaries, theme tokens, Rune's `help` tooltip and horizontal scroll APIs. Added `queries/overview/get_yearly_contributions.sql` and extended the worker-fetched Overview snapshot with local-date Pomodoro seconds and completed-session counts for the current year. Empty days remain presentation-only cells; interrupted active time counts toward duration but not completed count, and breaks are excluded.
- Added reusable `components/contribution_graph.rs`: Monday-first weeks, local month labels, five centralized duration thresholds, accent-derived Light/Dark cells, per-day localized hover help, legend, and horizontal scrolling. Overview composes the card without SQL or calendar positioning logic. Added English/Vietnamese messages and updated UI/database/testing guides and README.
- Added three calendar tests for empty/active dates, all intensities, leap and year boundaries, and month/weekday positions. Added a SQLite test for local-day aggregation, completed/interrupted distinction, break exclusion, and year bounds. Extended UI and localization coverage. Full 63-test Cargo suite, five Python tests, formatting, offline check, strict Clippy, strict Rustdoc, and `rune check` passed.
- Rendered generated weekly data in Light, Dark, and Vietnamese at 1120×900. Hovered December 12 to inspect the visible three-line tooltip. In a 600×500 Dark render, scrolled vertically to the card and horizontally by 324 points to later months; no layout warnings appeared. Live `rune dev` was not rerun for this feature; the actual Rune headless renderer was used for visual inspection.

## Session 24 – Native CI and Release Packaging

- Inspected Cargo/Rune pins, the Rune CLI command set, source-embedded assets, database path selection, Linux shared libraries, and package icon assets before choosing native Cargo release builds. Added a pinned Rust 1.99.1 toolchain and CI workflows for `main`/PR validation, a four-runner package matrix, and tag-only publication after all required builds.
- Added Linux Debian, Windows portable ZIP, and macOS app/ZIP/DMG packaging scripts. The macOS script supports optional Developer ID signing and notarization when all required secrets exist. Package file names include the Cargo version, OS, and architecture. Build artifacts are retained for 14 days.
- Added `docs/release.md` and linked it from README. The guide covers runner/format support, dependency pins, release tags, package locations, optional secrets, runtime requirements, and current verification limits. Ignored local `dist/` output.
- `actionlint` accepted all workflow files; `bash -n` accepted Unix package scripts. Installed the exact pinned Rune CLI revision into an isolated prefix and passed its `rune check -- --locked`. `cargo fmt --check`, offline locked Cargo check/test (63 passed), strict Clippy, strict Rustdoc, and a locked Linux release build passed. Built and inspected the `.deb`; its payload contained only the executable, desktop entry, icon, and license. A release-binary headless smoke run created its isolated application data directory but did not exit or produce a headless tree; it was stopped. Windows/macOS package execution, signing, notarization, and a GitHub-hosted release remain unverified until those runners and credentials are available.

## Session 25 – Product README, Benchmarks, and Branding

- Reviewed all six supplied screenshots and the existing transparent 1504×1504 PNG and 256×256 ICO. Used each screenshot once in the README, grouped by wide and compact layouts. Verified the current GitHub v0.0.6 release exists but predates the new native package workflow, so installation guidance links to the Releases page without inventing package downloads.
- Researched official Pomofocus, Forest, and Focus To-Do pages on 2026-12-13. The comparison distinguishes documented free, paid, and unspecified tiers. Added dynamic CI, release, source-version, and MIT badges; release/version/license SVGs responded, while the CI badge URL returned 404 before its workflow is pushed.
- Built the branded Linux release and `.deb`, measuring 24.36 MiB executable, 12.05 MiB package, and 25.89 MiB installed file payload. Launched the release app under isolated X11/Xvfb and measured eight-second Overview, History, and Timer RSS/CPU samples. Benchmarked the shipped SQL against 1,500 generated sessions using a new read-only development script; documented method, raw context, and limits in `docs/benchmark.md`. The X11 app ID matched `focustime`; Xvfb exposed an empty `_NET_WM_ICON` property, so window icon display remains unverified there.
- Added a Windows-only `embed-resource` build dependency and `build.rs`/`.rc` file to embed the existing ICO in the executable; Rune uses the existing PNG for Linux/Windows window icons. Linux `.desktop` and icon payload and the macOS ICNS bundle path were inspected. Native Windows/macOS builds and visual icon display remain unverified locally. No source artwork or application UI layout was changed.
- `cargo fmt --check`, offline locked check/test (63 tests), strict Clippy, strict Rustdoc, `rune check -- --locked`, and `actionlint` passed. README local links and six screenshot paths resolved; Python benchmark script parsed and ran. No benchmark fixture or package artifact was added to source control.

## Session 26 – README Screenshot Rendering

- Removed HTML image tags from Markdown table cells, which the editor preview displayed literally. Kept all six existing screenshots and added centered standalone images with concise captions under Main application and Compact layouts.
- Rendered README through markdown-it and Chrome. The screenshot section produced six image elements, no table, and no escaped image tags; all relative paths resolved. Visually inspected both wide and compact screenshots in the rendered preview. `git diff --check` and `cargo fmt --check` passed. No application code changed.

## Session 27 – Platform, Download, and Benchmark README

- Inspected all three native workflows, packaging scripts, release guide, current README, and live GitHub release metadata. The latest published v0.0.6 has zero package assets; the local CI workflow is not yet published on GitHub, so its old badge URL returns 404. Replaced it with a working neutral badge linked to the workflow source. No package asset URLs were invented.
- Added a horizontal platform matrix and a prominent Releases link before screenshots. Linux x86_64 `.deb` is locally verified; Windows x86_64 ZIP and macOS Apple Silicon/Intel ZIP/DMG are configured but unverified. Minimum Linux/Windows versions are unknown; macOS 11.0 is bundle metadata, not runtime verification.
- Added a standard-library Linux/X11 startup probe and ran ten fresh-profile/repeat-profile pairs in isolated temporary data directories. Updated the benchmark report and README with window and UI-response medians, 30-second process CPU/RSS samples over 60 points per scenario, and remeasured 1,000-run SQLite query medians against 1,500 seeded sessions. True cold OS-cache startup and standalone database initialization remain unmeasured.
- Rendered the README with GitHub-style Markdown table support and inspected the header/platform/download layout; all badges, logo, and six screenshot images loaded. The latest-release, Releases index, and badge URLs returned HTTP 200. Formatting, offline Cargo check and all 63 tests, Rune check, workflow syntax, Python compilation, and whitespace checks passed. Windows/macOS runtime and package availability remain unverified.

## Session 28 – v0.1.0 Release Asset Investigation

- Queried GitHub Actions run 49061091237 and the v0.1.0 Release API. Version validation, CI, Linux, Windows, macOS ARM64, macOS Intel, artifact download, six-file check, and publish all reported success. Four run artifacts were retained. The Intel job ran for 16m 41s and completed packaging and upload; GitHub documents `macos-15-intel` as an Intel runner.
- The release was already published at 03:21 UTC before the publish job started at 03:49 UTC. At 03:52 UTC the public API listed zero package assets, while the page's two assets were source archives. Unauthenticated requests for job logs returned HTTP 403 and artifact ZIP download returned HTTP 401, so exact CLI output and archive contents could not be read. No failed job or error message is present in public job metadata.
- Added an existing-release upload path using the six already downloaded files and post-publication API verification for all six nonempty `uploaded` assets. `actionlint`, Bash syntax, and local stubs for existing/new releases and complete/missing/empty assets passed. At 03:55 UTC the live v0.1.0 API still listed zero package assets. The Release was not changed; backfill from retained artifacts or an authorized run is still needed before claiming actual release success.

# 9. Next Steps

1. Read `AGENTS.md` and verify the current project state.
2. Inspect existing Rune and Rune Kit APIs.
3. Review the requested feature and existing implementation before editing.
4. Implement the authorized feature.
5. Run appropriate tests and Rune CLI validation.
6. Update this document and report the completed feature.

---

# 10. Progress Update Rules

Every agent must follow these rules:

- Update this document after each independently completed feature.
- Record actual implementation and testing results.
- Keep completed, pending, and blocked tasks separate.
- Never delete previous session history.
- Never fabricate test results.
- Never mark unverified functionality as fully tested.
- Record unfinished work before ending a session.
- Preserve enough technical context for another session or agent to continue without repeating previous work.

**This document must always reflect the actual state of the repository, not the agent's assumptions.**

# 11. Testing Convention

- Put all deterministic logic, integration, persistence, and headless UI tests in the root `tests/` directory, importing the `focustime` library normally.
- Add meaningful tests for new behavior without duplicating existing integration coverage.
- All tests must be discovered and executable through `cargo test`.

# 12. UI Component Convention

- Put shared FocusTime layout patterns in `src/ui/components/`; use semantic colors from `ui::theme` and pass localized display strings from the page.
- Use `page_surface` for full-size page backgrounds and `settings_group`/`setting_row` for Settings-style groups. Keep page-specific controls, callbacks and business state in their owning page or focused component.
- Use `data_layout` for Overview/History cards. Keep SQLite connections and SQL out of UI modules; add SQL in `queries/` and migrations in `migrations/`, then execute them through the database worker.
- Start pages with meaningful content. Keep functional filters and section headings; avoid page titles or generic descriptions that repeat the active sidebar destination.
- Prefer existing Rune Kit controls for interaction behavior. Keep patterns local when they serve only one area, as with the Sidebar navigation item and Timer clock layout.

# 13. Documentation Convention

- Keep Rustdoc on public custom APIs and explain non-obvious behavior, error conditions, and panics where relevant.
- Keep architecture, systems, UI component, and testing guides in `docs/`; link them from README. Update the relevant guide when behavior or boundaries change.
- Use `AGENTS.md` and `PROGRESS.md` for implementation and verification status rather than repeating detailed technical guides.
