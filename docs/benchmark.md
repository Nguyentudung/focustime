# Linux benchmark snapshot

Measured on **2026-12-13** from the FocusTime 0.0.6 source tree. These are observations from one Linux machine, not platform guarantees. Windows and macOS have not been benchmarked.

## Environment and method

- **Host:** Intel Core Ultra 5 322, 6 logical CPUs, 14 GiB RAM; Ubuntu 26.04.1 LTS, kernel 7.0.0-48-generic, x86_64.
- **Build:** `cargo build --release --offline --locked --bin focustime` with Rust 1.99.1; release profile uses size optimization, LTO, one codegen unit, symbol stripping, and abort on panic.
- **Display:** Xvfb, 1280×800×24, X11 forced by unsetting `WAYLAND_DISPLAY`; FocusTime window 1080×660. `xdotool` selected pages and started the countdown. No other FocusTime process ran in that display.
- **Data:** the standard-library generator's `large` preset, seed 42, anchor 2026-12-13: exactly 1,500 sessions in an isolated `/tmp` SQLite file. History initially renders its first 100 rows and loads more on demand.
- **Process sampling:** the release app used a copy of the 1,500-session fixture. `/proc/<pid>/status` `VmRSS` was sampled every 0.5 seconds for 30 seconds (60 samples) in each scenario, after a two-second settling period. CPU is the change in process user+system ticks from `/proc/<pid>/stat`, divided by elapsed wall time and `CLK_TCK=100`; 100% means one fully busy logical CPU. RSS values are the mean and sampled peak, not single snapshots. One process visited Overview, History, then Timer, and started a 30-second countdown sample. At this kernel tick resolution, a small idle cost may round to 0.00%.
- **Startup:** `scripts/benchmark_startup.py` ran ten fresh-profile / repeat-profile pairs on the same Xvfb display. Each fresh launch had new isolated settings and database directories; its repeat reused those files after the first process exited. Timing begins immediately before `Popen` of the release executable. “Window” ends when `xwininfo` first finds the 1080×660 X11 window. “UI response” ends only after the Overview card paints, a synthetic click selects Timer, and the main area redraws. The script polls at 5 ms intervals and reports medians. This tests app-profile initialization versus reuse; **the OS file cache was not cleared**, so a true cold-cache startup time was not measured. It also does not isolate the database initialization time.
- **SQLite:** `scripts/benchmark_sql.py` opens the fixture read-only and executes the shipped SQL files, with 20 warm-ups and 1,000 timed executions per query on one connection. Durations include fetching all returned rows; the table reports median and 95th percentile. This isolates SQLite query time, not the Rust worker or UI rendering.

## Size

| Artifact | Bytes | MiB |
| --- | ---: | ---: |
| Stripped Linux release executable | 25,547,520 | 24.36 |
| Compressed Debian package | 12,640,154 | 12.05 |
| Installed Debian file payload, including icon and desktop entry | 27,147,424 | 25.89 |

Installed payload is the sum of regular file lengths after `dpkg-deb --extract`; filesystem allocation and system libraries are excluded. The package contains no SQLite database or generated fixture.

## Startup

| Launch condition | Window discoverable, median | Timer navigation response, median | Repetitions |
| --- | ---: | ---: | ---: |
| Fresh application profile | 203.7 ms | 245.9 ms | 10 |
| Repeat launch with the same profile | 201.3 ms | 246.7 ms | 10 |

These timings include process startup and window creation. The response measurement additionally requires a painted Overview card and a processed click; it is not merely a process-launch timestamp. The first fresh-profile trial took 335.9 ms to show its window, illustrating run-to-run variation. “Fresh profile” should not be read as “cold OS cache.”

## Application process

| Scenario, 30-second window | Mean RSS | Sampled peak RSS | CPU, one-core basis |
| --- | ---: | ---: | ---: |
| Overview idle, 1,500 sessions | 158.90 MiB | 162.71 MiB | 0.00% |
| History, 1,500 stored sessions, first 100 visible | 186.80 MiB | 195.01 MiB | 0.00% |
| Timer idle after visiting History | 184.02 MiB | 194.07 MiB | 0.03% |
| Timer countdown after visiting History | 184.89 MiB | 186.68 MiB | 1.43% |

The process kept allocations after navigating from History to Timer, so the last two RSS rows reflect that navigation order. The countdown visibly advanced while measured. Each scenario was one 30-second run with 60 memory samples, not a cross-machine or multi-run confidence interval. Graphics driver, font inventory, window server, and cache state affect the numbers.

## SQLite read queries

| Shipped query | Median | 95th percentile |
| --- | ---: | ---: |
| History page of 100 rows | 0.0604 ms | 0.0657 ms |
| Seven-day total focus time | 0.0455 ms | 0.0487 ms |
| Completed focus count | 0.0044 ms | 0.0048 ms |
| Average completed focus duration | 0.0070 ms | 0.0073 ms |
| Daily focus query for one day | 0.0456 ms | 0.0475 ms |
| Timer mode distribution | 0.0177 ms | 0.0185 ms |
| Current-year contribution aggregation | 0.5263 ms | 0.5407 ms |

SQLite values came from a warm local file cache and should not be treated as cold-start database latency. Database migration and first-open duration were not isolated from application startup in this run; **database initialization: Not measured**.

## Reproduce

```sh
cargo build --release --locked --bin focustime
bash scripts/package-linux.sh 0.0.6
python3 scripts/generate_test_data.py --preset large --seed 42 --anchor-date 2026-12-13 \
  --database /tmp/focustime-benchmark-data/focustime/sessions.sqlite3
python3 scripts/benchmark_sql.py \
  --database /tmp/focustime-benchmark-data/focustime/sessions.sqlite3 \
  --anchor-date 2026-12-13
python3 scripts/benchmark_startup.py --pairs 10
```

Use the current Cargo version for the package command. The generator refuses production application-data paths and asks for `--reset --confirm-reset` before replacing an existing custom fixture. The startup script needs Linux Xvfb, `xwininfo`, and the system X11/XTest libraries; it creates temporary profiles and never selects user data. Choose a free `--display` if `:97` is occupied. For the process measurements, start `Xvfb :97 -screen 0 1280x800x24 -nolisten tcp`, copy the fixture into an isolated `FOCUSTIME_DATA_HOME/focustime/sessions.sqlite3`, and launch with `DISPLAY=:97`, `XDG_SESSION_TYPE=x11`, `WAYLAND_DISPLAY` unset, and temporary `XDG_CONFIG_HOME`. Visit Overview, History, and Timer, start the countdown, and sample `/proc` as described above; terminate the app and Xvfb afterward.
