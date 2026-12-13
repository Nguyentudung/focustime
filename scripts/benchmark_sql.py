#!/usr/bin/env python3
"""Time FocusTime's shipped read-only SQL against an explicit SQLite database."""

import argparse
from datetime import date, datetime, time, timedelta
from pathlib import Path
import sqlite3
from statistics import median
from time import perf_counter_ns


ROOT = Path(__file__).resolve().parents[1]
QUERIES = {
    "history page (100)": ("history/get_sessions.sql", lambda week, year: (None, None, 100, 0)),
    "total focus": ("overview/get_total_focus_time.sql", lambda week, year: week),
    "completed focus": ("overview/get_completed_sessions.sql", lambda week, year: week),
    "average focus": ("overview/get_average_focus_time.sql", lambda week, year: week),
    "daily focus": ("overview/get_daily_focus_activity.sql", lambda week, year: week),
    "mode distribution": ("overview/get_mode_distribution.sql", lambda week, year: week),
    "year contributions": ("overview/get_yearly_contributions.sql", lambda week, year: year),
}


def local_start(day):
    return int(datetime.combine(day, time.min).timestamp())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--database", type=Path, required=True)
    parser.add_argument("--anchor-date", type=date.fromisoformat, required=True)
    parser.add_argument("--iterations", type=int, default=1000)
    args = parser.parse_args()
    if args.iterations < 20:
        parser.error("--iterations must be at least 20")
    if not args.database.is_file():
        parser.error("--database must be an existing SQLite file")

    first = args.anchor_date - timedelta(days=6)
    week = (local_start(first), local_start(args.anchor_date + timedelta(days=1)))
    year = (local_start(date(args.anchor_date.year, 1, 1)),
            local_start(date(args.anchor_date.year + 1, 1, 1)))
    # URI mode=ro guarantees the benchmark cannot insert, migrate, or reset rows.
    connection = sqlite3.connect(args.database.resolve().as_uri() + "?mode=ro", uri=True)
    try:
        count = connection.execute("SELECT COUNT(*) FROM sessions").fetchone()[0]
        print(f"database={args.database} rows={count} iterations={args.iterations}")
        print("query                         median_ms   p95_ms")
        for name, (relative, bind) in QUERIES.items():
            query = (ROOT / "queries" / relative).read_text()
            params = bind(week, year)
            cursor = connection.cursor()
            for _ in range(20):
                cursor.execute(query, params).fetchall()
            samples = []
            for _ in range(args.iterations):
                started = perf_counter_ns()
                cursor.execute(query, params).fetchall()
                samples.append((perf_counter_ns() - started) / 1_000_000)
            samples.sort()
            p95 = samples[int((len(samples) - 1) * 0.95)]
            print(f"{name:28} {median(samples):9.4f} {p95:8.4f}")
    finally:
        connection.close()


if __name__ == "__main__":
    main()
