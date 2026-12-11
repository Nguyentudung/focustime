# Timer and time formatting

`src/timer.rs` contains the Rune-independent `Timer` and `TimerMode`. Built-in durations are 25 minutes for focus, 5 for a short break, and 15 for a long break. `Timer::with_durations` accepts settings-provided minute values; settings parsing bounds persisted values before constructing the timer. `Timer::set_durations` stores edits and resets a stopped timer. A running session keeps its current remaining time until it stops.

The timer stores remaining seconds at the last start or pause and a logical-clock start time. `remaining(now)` subtracts elapsed time and clamps at zero; `displayed_seconds(now)` rounds upward. `start`, `pause`, `reset`, `select_mode`, and `tick` handle transitions. `tick` returns true once when a running countdown reaches zero. At zero, a later `start` begins a fresh session. Changing mode stops and resets only when the mode differs.

`next_wake(now)` gives Rune the next deadline at which the displayed whole second changes. This avoids a background worker and keeps the countdown independent of redraw frequency. `State::tick_timer` owns the focus/break sequence and completed-session count, separate from the timer's countdown mechanics. `src/utils/time.rs::format_time` converts whole seconds to `MM:SS`, with minutes allowed beyond two digits.

Unit tests beside these modules cover wake deadlines, edited durations during a run, backward clock values, and formatting boundaries. Integration tests in `tests/timer.rs`, `tests/settings.rs`, and `tests/page_render.rs` cover transitions, configured break intervals, and the visible Timer page. Add new countdown edge cases to `timer.rs`; test UI controls through headless integration tests.
