#!/usr/bin/env python3
"""Create reproducible FocusTime SQLite datasets for development and UI tests."""

import argparse
from datetime import date, datetime, time, timedelta
import os
from pathlib import Path
import random
import sqlite3


ROOT = Path(__file__).resolve().parents[1]
MIGRATION = ROOT / "migrations" / "001_initial_schema.sql"
DEV_DATABASE = ROOT / ".focustime-dev" / "sessions.sqlite3"
PRESETS = {"empty": 0, "small": 6, "weekly": 56, "large": 1500, "edge": 18}
COLUMNS = {
    "id", "session_key", "mode", "planned_seconds", "active_seconds",
    "started_at", "ended_at", "status", "finalized",
}


def protected_directories():
    """Return ordinary and overridden application data locations."""
    home = Path.home()
    candidates = [
        home / ".local" / "share" / "focustime",
        home / "Library" / "Application Support" / "focustime",
        home / "AppData" / "Local" / "focustime",
    ]
    for variable in ("XDG_DATA_HOME", "LOCALAPPDATA", "APPDATA", "FOCUSTIME_DATA_HOME"):
        if os.environ.get(variable):
            candidates.append(Path(os.environ[variable]) / "focustime")
    return [path.resolve() for path in candidates]


def safe_path(path):
    """Reject the normal application data tree, including symlink aliases."""
    target = path.expanduser().resolve()
    for directory in protected_directories():
        if target == directory or directory in target.parents:
            raise ValueError(f"refusing production application data path: {target}")
    return target


def validate_schema(connection):
    """Validate the current v1 table before any insert or reset."""
    version = connection.execute("PRAGMA user_version").fetchone()[0]
    columns = {row[1] for row in connection.execute("PRAGMA table_info(sessions)")}
    if version != 1 or columns != COLUMNS:
        raise ValueError("target is not a FocusTime schema v1 database")
    definition = connection.execute(
        "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = 'sessions'"
    ).fetchone()
    if not definition or not all(token in definition[0] for token in (
        "CHECK", "session_key TEXT NOT NULL UNIQUE", "active_seconds <= planned_seconds",
        "status != 'completed' OR active_seconds = planned_seconds",
    )):
        raise ValueError("session constraints do not match FocusTime schema v1")
    if connection.execute("PRAGMA integrity_check").fetchone()[0] != "ok":
        raise ValueError("target database failed SQLite integrity_check")


def session_rows(count, preset, seed, anchor):
    """Build varied local-time sessions with intentional inactive dates."""
    rng = random.Random(seed)
    horizon = {"empty": 1, "small": 12, "weekly": 35, "large": 180, "edge": 28}[preset]
    active_days = [offset for offset in range(horizon) if offset % 6 not in (2, 5)]
    guaranteed = [
        ("pomodoro", "completed"),
        ("pomodoro", "interrupted"),
        ("short_break", "completed"),
        ("long_break", "completed"),
    ]
    rows = []
    for index in range(count):
        mode, status = guaranteed[index] if index < len(guaranteed) else (
            rng.choices(["pomodoro", "short_break", "long_break"], [7, 2, 1])[0],
            "interrupted" if rng.random() < (0.4 if preset == "edge" else 0.16) else "completed",
        )
        day_offset = active_days[index % len(active_days)] if index < min(count, len(active_days)) else rng.choice(active_days)
        day = anchor - timedelta(days=day_offset)
        hour = rng.randint(7, 20)
        minute = rng.randint(0, 58)
        started = int(datetime.combine(day, time(hour, minute)).timestamp())
        # A user can change timer lengths, so records need more than one plan per mode.
        plans = {
            "pomodoro": (1500, 1200, 1800, 2700),
            "short_break": (300, 420, 600),
            "long_break": (900, 1200, 1500),
        }
        planned = plans[mode][0 if index < len(guaranteed) else rng.randrange(len(plans[mode]))]
        if status == "completed":
            actual = planned
        else:
            actual = max(1, int(planned * rng.uniform(0.05, 0.9)))
        paused = rng.randint(0, 360) if rng.random() < 0.35 else 0
        ended = started + actual + paused
        rows.append((
            f"fixture-{preset}-{seed}-{anchor.isoformat()}-{index}", mode,
            planned, actual, started, ended, status, 1,
        ))
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--preset", choices=PRESETS, default="small")
    parser.add_argument("--count", type=int, help="override the preset record count")
    parser.add_argument("--seed", type=int, default=42)
    parser.add_argument("--anchor-date", type=date.fromisoformat, default=date.today(),
                        help="local YYYY-MM-DD date for the newest activity")
    parser.add_argument("--database", type=Path,
                        help="custom test SQLite path (default: project development database)")
    parser.add_argument("--reset", action="store_true", help="delete existing test sessions")
    parser.add_argument("--confirm-reset", action="store_true",
                        help="explicitly confirm --reset after schema validation")
    args = parser.parse_args()
    count = PRESETS[args.preset] if args.count is None else args.count
    if count < 0:
        parser.error("--count must be nonnegative")
    if args.confirm_reset and not args.reset:
        parser.error("--confirm-reset requires --reset")
    if args.reset and not args.confirm_reset:
        parser.error("--reset requires --confirm-reset")
    try:
        target = safe_path(args.database or DEV_DATABASE)
        if args.database is None and target != DEV_DATABASE.absolute():
            raise ValueError("dedicated development database path must not be a symlink")
        exists = target.exists()
        if exists and not target.is_file():
            raise ValueError("target exists and is not a regular database file")
        if exists and not args.reset and args.database is not None:
            raise ValueError("target already exists; use --reset --confirm-reset to replace test records")
        target.parent.mkdir(parents=True, exist_ok=True)
        connection = sqlite3.connect(target)
        try:
            if not exists:
                connection.executescript("BEGIN;\n" + MIGRATION.read_text() + "\nCOMMIT;")
            validate_schema(connection)
            rows = session_rows(count, args.preset, args.seed, args.anchor_date)
            with connection:
                if exists and (args.reset or args.database is None):
                    connection.execute("DELETE FROM sessions")
                connection.executemany(
                    "INSERT INTO sessions (session_key, mode, planned_seconds, active_seconds, "
                    "started_at, ended_at, status, finalized) VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
                    rows,
                )
            totals = connection.execute(
                "SELECT mode, status, COUNT(*) FROM sessions GROUP BY mode, status "
                "ORDER BY mode, status"
            ).fetchall()
            print(f"Database: {target}\nPreset: {args.preset}; seed: {args.seed}; "
                  f"anchor: {args.anchor_date}; records: {len(rows)}")
            for mode, status, total in totals:
                print(f"  {mode} / {status}: {total}")
            if args.database is None:
                print("Launch this dataset with: rune dev")
        finally:
            connection.close()
    except (ValueError, OSError, sqlite3.DatabaseError) as error:
        parser.exit(2, f"error: {error}\n")


if __name__ == "__main__":
    main()
