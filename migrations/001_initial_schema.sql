-- A session starts as interrupted and becomes completed only at natural countdown zero.
-- This leaves the last checkpoint as a useful interrupted record after abrupt termination.
CREATE TABLE sessions (
    id INTEGER PRIMARY KEY,
    session_key TEXT NOT NULL UNIQUE,
    mode TEXT NOT NULL CHECK (mode IN ('pomodoro', 'short_break', 'long_break')),
    planned_seconds INTEGER NOT NULL CHECK (planned_seconds > 0),
    active_seconds INTEGER NOT NULL DEFAULT 0 CHECK (active_seconds >= 0 AND active_seconds <= planned_seconds),
    started_at INTEGER NOT NULL,
    ended_at INTEGER NOT NULL,
    status TEXT NOT NULL DEFAULT 'interrupted' CHECK (status IN ('completed', 'interrupted')),
    finalized INTEGER NOT NULL DEFAULT 0 CHECK (finalized IN (0, 1)),
    CHECK (ended_at >= started_at),
    CHECK (status != 'completed' OR active_seconds = planned_seconds)
);

CREATE INDEX sessions_started_at_desc ON sessions(started_at DESC, id DESC);
CREATE INDEX sessions_mode_status_started ON sessions(mode, status, started_at);

PRAGMA user_version = 1;
