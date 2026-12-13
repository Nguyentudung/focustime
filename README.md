<div align="center">
  <img src="assets/logo/logo-icon.png" alt="FocusTime logo" width="96">
  <h1>FocusTime</h1>
  <p>A calm, local-first focus timer.</p>
  <p>
    <a href=".github/workflows/ci.yml"><img src="https://img.shields.io/badge/CI-workflow%20pending-lightgrey" alt="CI workflow pending publication"></a>
    <a href="https://github.com/Nguyentudung/focustime/releases"><img src="https://img.shields.io/github/v/release/Nguyentudung/focustime?label=release" alt="Latest release"></a>
    <a href="Cargo.toml"><img src="https://img.shields.io/badge/dynamic/toml?url=https%3A%2F%2Fraw.githubusercontent.com%2FNguyentudung%2Ffocustime%2Fmain%2FCargo.toml&amp;query=%24.package.version&amp;label=version&amp;color=blue" alt="Current source version"></a>
    <a href="LICENSE"><img src="https://img.shields.io/github/license/Nguyentudung/focustime" alt="MIT license"></a>
  </p>
  <p>
    <a href="#supported-platforms"><img src="https://img.shields.io/badge/Linux-x86__64-2ea44f" alt="Linux x86_64"></a>
    <a href="#supported-platforms"><img src="https://img.shields.io/badge/Windows-x86__64-0078d4" alt="Windows x86_64; native verification pending"></a>
    <a href="#supported-platforms"><img src="https://img.shields.io/badge/macOS-ARM64%20%7C%20Intel-6e7781" alt="macOS ARM64 and Intel; native verification pending"></a>
  </p>
</div>

## Supported Platforms

The native package workflow targets these systems. **Only the Linux x86_64 package has been built and inspected locally; Windows and macOS packages still need native runner verification.** Minimum Linux and Windows versions have not been established.

| | Linux | Windows | macOS |
| --- | --- | --- | --- |
| CPU architecture | x86_64 | x86_64 | Apple Silicon (aarch64), Intel (x86_64) |
| Minimum OS | Not established; tested on Ubuntu 26.04.1 | Not established | 11.0 declared in the app bundle; runtime unverified |
| Configured format | `.deb` | Portable `.zip` | `.zip` and `.dmg` for each architecture |
| Verification and availability | `.deb` built and inspected locally; no published package asset | Native build configured; not yet verified or published | Native builds configured; not yet verified or published |

## Download

<p align="center"><a href="https://github.com/Nguyentudung/focustime/releases/latest"><strong>⬇ View the latest FocusTime release</strong></a></p>

The latest published release checked on **2026-12-13**, **v0.0.6**, contains **no downloadable package assets**. The formats below are configured for future releases; use [build from source](#build-from-source) until a release lists the file for your system. The [release guide](docs/release.md) explains package contents and runtime requirements.

| System | Package to look for on [Releases](https://github.com/Nguyentudung/focustime/releases) | Current download status |
| --- | --- | --- |
| Linux x86_64 | `focustime-vVERSION-linux-x86_64.deb` | Not published; local `.deb` build verified |
| Windows x86_64 | `focustime-vVERSION-windows-x86_64.zip` | Not published; portable ZIP configured |
| macOS Apple Silicon | `focustime-vVERSION-macos-aarch64.zip` or `.dmg` | Not published; native build configured |
| macOS Intel | `focustime-vVERSION-macos-x86_64.zip` or `.dmg` | Not published; native build configured |

The workflow does not produce an AppImage or Windows installer. macOS packages are unsigned unless signing is configured.

### Build from source

Install the pinned Rust toolchain from `rust-toolchain.toml` and the platform libraries needed by Rune. On Linux, the [release guide](docs/release.md) lists build dependencies. Then:

```sh
git clone https://github.com/Nguyentudung/focustime.git
cd focustime
cargo build --release --locked --bin focustime
./target/release/focustime
```

On Windows the executable ends in `.exe`; on macOS run `target/release/focustime`. For development, run `python3 scripts/generate_test_data.py --preset weekly` followed by `rune dev`. Debug builds use an ignored test database; release builds select the user data directory. See [testing](docs/testing.md) before generating fixture data.

## Screenshots

### Main application

<p align="center"><img src="docs/screenshots/horizontal-01.png" alt="Dark Overview with focus statistics, daily activity, and contribution calendar" width="820"></p>
<p align="center"><em>Overview: real session totals, seven-day activity, and a current-year focus calendar.</em></p>

<p align="center"><img src="docs/screenshots/horizontal-02.png" alt="Light Pomodoro timer" width="720"></p>
<p align="center"><em>Timer: focus and break modes with straightforward controls.</em></p>

<p align="center"><img src="docs/screenshots/horizontal-03.png" alt="Dark History and date filter" width="720"></p>
<p align="center"><em>History: recorded sessions and a local-calendar date filter.</em></p>

<p align="center"><img src="docs/screenshots/horizontal-04.png" alt="Dark Settings" width="720"></p>
<p align="center"><em>Settings: appearance, timer durations, and motion preferences.</em></p>

### Compact layouts

<p align="center">
  <img src="docs/screenshots/vertical-01.png" alt="Compact Settings layout" width="240">
  &nbsp;&nbsp;
  <img src="docs/screenshots/vertical-02.png" alt="Compact Long Break timer" width="240">
</p>
<p align="center"><em>Settings and Long Break remain usable in narrower windows.</em></p>

## Introduction

FocusTime is a native desktop Pomodoro app for focused work and deliberate breaks. It records sessions in a local SQLite database and presents your progress without requiring an account, network connection, or subscription. The interface stays small: a timer, an overview, a history, and settings.

## Key features

- **Focus and breaks:** Pomodoro, Short Break, and Long Break modes with start, pause, resume, and reset. Set each duration and the long-break interval in Settings.
- **Local history:** completed and interrupted sessions, actual versus planned duration, local-calendar filters for Today, This Week, This Month, and All Time, and incremental loading for long lists.
- **Overview:** seven-day focus totals and activity bars, completed-session count, average completed duration, timer-mode distribution, and a current-year contribution calendar. Empty days remain empty; focus time comes from SQLite.
- **Personalization:** Light, Dark, or automatic theme; six accent choices; installed system font selection; English and Vietnamese; animation speed and reduced-motion controls. Preferences persist locally.

FocusTime currently has no cloud sync, task manager, app blocker, tray integration, startup integration, or sound notifications.

## Performance benchmark

Measured on one Linux machine with a release build and an isolated 1,500-session database. These are **hardware-specific observations**, not Windows or macOS results or minimum-system guarantees. The [full benchmark report](docs/benchmark.md) includes the method, limits, and reproduction commands.

### Application performance

| Metric | Result |
| --- | --- |
| Cold startup time | **Not measured** with a cold OS file cache; fresh application profile: **203.7 ms median** to X11 window appearance |
| Warm startup time | **201.3 ms median** to X11 window appearance on a repeat launch with the same profile |
| Time until main window is responsive | **245.9 ms fresh / 246.7 ms repeat**, median time to a painted Overview and processed Timer navigation click |
| Idle CPU usage | **0.00%** of one CPU core on Overview over 30 seconds; **0.03%** on Timer after visiting History |
| Active timer CPU usage | **1.43%** of one CPU core during a 30-second countdown sample |
| Idle RAM usage | **184.02 MiB mean RSS** on Timer after visiting History |
| Overview page RAM usage | **158.90 MiB mean RSS** with 1,500 sessions |
| History page RAM usage | **186.80 MiB mean RSS** with 1,500 sessions stored and the first 100 visible |

### Application size

| Metric | Result |
| --- | --- |
| Release executable size | **24.36 MiB** (25,547,520 bytes) |
| Linux `.deb` package size | **12.05 MiB** (12,640,154 bytes) |
| Installed application file payload | **25.89 MiB** (27,147,424 bytes); excludes filesystem allocation and system libraries |

### Database performance

| Metric | Result |
| --- | --- |
| Database initialization | **Not measured** separately from application startup |
| History query | **0.0604 ms median** for 100 rows |
| Overview statistics queries | **0.0455 ms** total focus, **0.0044 ms** completed count, **0.0070 ms** average duration (separate medians) |
| Activity heatmap aggregation | **0.5263 ms median** for the current year |

**Method:** Intel Core Ultra 5 322 (6 logical CPUs, 14 GiB RAM), Ubuntu 26.04.1 LTS x86_64, Rust 1.99.1 size-optimized release build, Xvfb/X11, and a seeded 1,500-row SQLite fixture. Startup used 10 fresh-profile/repeat-profile pairs; “fresh” means new app data, **not** cleared OS caches. CPU and RSS came from `/proc` over 30 seconds with 60 memory samples per page; RSS values are means. SQLite medians used 20 warm-ups and 1,000 timed executions per query with all rows fetched. The [report](docs/benchmark.md) records sampled peaks, p95 query times, and exact procedures.

## Feature comparison

The table describes documented capabilities as of **2026-12-13**. “Tier unspecified” means the product's official page lists the feature but does not establish whether it is free. Forest emphasizes distraction blocking, Focus To-Do includes tasks, and Pomofocus runs in a browser.

| Capability                   | FocusTime                  | [Pomofocus](https://pomofocus.io/)           | [Forest](https://www.forestapp.cc/)            | [Focus To-Do](https://www.focustodo.cn/)           |
| ---------------------------- | -------------------------- | -------------------------------------------- | ---------------------------------------------- | -------------------------------------------------- |
| Focus timer                  | Free                       | Basic                                        | Free                                           | Advertised; free download                          |
| Focus history and statistics | Free, local                | Basic visual reports; yearly reports Premium | Free focus tracking; Focus Analytics Plus      | Historical statistics advertised; tier unspecified |
| Year-level activity view     | Free contribution calendar | Yearly Reports Premium                       | Analytics Plus; no equivalent calendar claimed | Tier and calendar format unspecified               |
| Pause an active session      | Free                       | Tier not verified                            | Pro/Plus                                       | Tier not verified                                  |
| Tasks or project tracking    | Not available              | Tasks Basic; projects Premium                | Focus tags Plus                                | Task management advertised; tier unspecified       |
| App blocking                 | Not available              | Not listed on official feature page          | Deep Focus Free                                | Tier not verified                                  |
| Ad-free use                  | No ads in FocusTime        | No Ads Premium                               | Plus removes occasional Free-tier ads          | Tier not verified                                  |
| Cross-device sync            | Not available              | Not verified                                 | Account sync advertised                        | Sync advertised; tier unspecified                  |

The [Pomofocus feature list](https://pomofocus.io/) separates Basic and Premium features. [Forest's Free/Plus comparison](https://www.forestapp.cc/) identifies Focus Analytics, pause, and ad removal as paid-tier capabilities while keeping the core timer and Deep Focus free. [Focus To-Do's official site](https://www.focustodo.cn/) lists history, tasks, and synchronization; its [App Store listing](https://apps.apple.com/us/app/focus-to-do-focus-timer-tasks/id966057213) says “Free · In-App Purchases” without a feature-by-tier matrix. Pricing and tiers can change; check those pages before choosing an app.

## Technology stack and architecture

FocusTime uses **Rust**, **Rune/Rune Kit** for native UI, **SQLite** for local sessions, **Fluent** for English and Vietnamese, and **GitHub Actions** for checks and native packages. SQL lives in `queries/` and `migrations/`, outside Rust source; a background worker keeps database access off the UI thread. UI pages compose shared components and semantic themes.

For details, see [architecture](docs/architecture.md), [UI](docs/ui.md), [database](docs/database.md), [timer](docs/timer.md), [settings](docs/settings.md), [localization](docs/localization.md), and [CI/releases](docs/release.md).

## Roadmap

Platform startup, tray, and sound integrations remain planned. They are absent from the current app. The source and [issues](https://github.com/Nguyentudung/focustime/issues) provide the current development context.

## Contributing

Issues and pull requests are welcome. Read [AGENTS.md](AGENTS.md) for project conventions and [the testing guide](docs/testing.md) for isolated databases and UI checks. Before submitting a change, run:

```sh
cargo fmt --check
cargo check --locked
cargo test --locked
cargo clippy --all-targets --all-features --locked -- -D warnings
RUSTDOCFLAGS='-D missing_docs -D rustdoc::broken_intra_doc_links' cargo doc --no-deps --locked
rune check -- --locked
```

## License

FocusTime is open source under the [MIT License](LICENSE).
