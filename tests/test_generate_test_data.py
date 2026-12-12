"""Standard-library regression tests for the development data generator."""

from pathlib import Path
import os
import shutil
import sqlite3
import subprocess
import tempfile
import unittest


SCRIPT = Path(__file__).resolve().parents[1] / "scripts" / "generate_test_data.py"


class GeneratorTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix="focustime-generator-test-")
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)

    def run_generator(self, *args, env=None, script=SCRIPT):
        return subprocess.run(
            ["python3", str(script), *map(str, args)],
            capture_output=True,
            text=True,
            env=env,
            check=False,
        )

    def test_every_preset_respects_schema_and_requested_count(self):
        for preset, expected in (
            ("empty", 0), ("small", 6), ("weekly", 56),
            ("large", 1500), ("edge", 18),
        ):
            with self.subTest(preset=preset):
                database = self.root / f"{preset}.sqlite3"
                result = self.run_generator(
                    "--preset", preset, "--database", database,
                    "--anchor-date", "2026-12-12", "--seed", 9,
                )
                self.assertEqual(result.returncode, 0, result.stderr)
                with sqlite3.connect(database) as connection:
                    self.assertEqual(connection.execute("PRAGMA user_version").fetchone()[0], 1)
                    self.assertEqual(connection.execute("PRAGMA integrity_check").fetchone()[0], "ok")
                    self.assertEqual(connection.execute("SELECT COUNT(*) FROM sessions").fetchone()[0], expected)
                    if preset in ("weekly", "large"):
                        self.assertGreater(connection.execute(
                            "SELECT COUNT(DISTINCT planned_seconds) FROM sessions"
                        ).fetchone()[0], 3)
                    self.assertEqual(connection.execute(
                        "SELECT COUNT(*) FROM sessions WHERE status = 'completed' "
                        "AND active_seconds != planned_seconds"
                    ).fetchone()[0], 0)

    def test_seed_and_anchor_reproduce_rows_and_count_override(self):
        rows = []
        for name in ("first", "second"):
            database = self.root / f"{name}.sqlite3"
            result = self.run_generator(
                "--count", 27, "--database", database,
                "--seed", 71, "--anchor-date", "2025-03-10",
            )
            self.assertEqual(result.returncode, 0, result.stderr)
            with sqlite3.connect(database) as connection:
                rows.append(connection.execute(
                    "SELECT session_key, mode, planned_seconds, active_seconds, "
                    "started_at, ended_at, status FROM sessions ORDER BY session_key"
                ).fetchall())
        self.assertEqual(rows[0], rows[1])
        self.assertEqual(len(rows[0]), 27)

    def test_existing_records_need_explicit_reset_confirmation(self):
        database = self.root / "existing.sqlite3"
        self.assertEqual(self.run_generator("--database", database).returncode, 0)
        self.assertNotEqual(self.run_generator("--database", database).returncode, 0)
        self.assertNotEqual(self.run_generator("--database", database, "--reset").returncode, 0)
        self.assertEqual(self.run_generator(
            "--database", database, "--reset", "--confirm-reset", "--preset", "empty"
        ).returncode, 0)
        with sqlite3.connect(database) as connection:
            self.assertEqual(connection.execute("SELECT COUNT(*) FROM sessions").fetchone()[0], 0)

    def test_default_development_database_refreshes_without_touching_user_data(self):
        project = self.root / "project"
        (project / "scripts").mkdir(parents=True)
        (project / "migrations").mkdir()
        script = project / "scripts/generate_test_data.py"
        shutil.copy2(SCRIPT, script)
        shutil.copy2(SCRIPT.parents[1] / "migrations/001_initial_schema.sql",
                     project / "migrations/001_initial_schema.sql")
        user_data = self.root / "user-data/focustime/sessions.sqlite3"
        user_data.parent.mkdir(parents=True)
        with sqlite3.connect(user_data) as connection:
            connection.executescript((project / "migrations/001_initial_schema.sql").read_text())
            connection.execute(
                "INSERT INTO sessions (session_key, mode, planned_seconds, active_seconds, "
                "started_at, ended_at, status, finalized) "
                "VALUES ('real-session', 'pomodoro', 1500, 1500, 1, 1501, 'completed', 1)"
            )
        env = os.environ.copy()
        env["HOME"] = str(self.root / "home")
        env["XDG_DATA_HOME"] = str(self.root / "user-data")
        env.pop("FOCUSTIME_DATA_HOME", None)
        dev_db = project / ".focustime-dev/sessions.sqlite3"
        for preset, count in (("weekly", 56), ("empty", 0), ("small", 6), ("large", 1500)):
            result = self.run_generator("--preset", preset, env=env, script=script)
            self.assertEqual(result.returncode, 0, result.stderr)
            self.assertIn("Launch this dataset with: rune dev", result.stdout)
            with sqlite3.connect(dev_db) as connection:
                self.assertEqual(connection.execute("SELECT COUNT(*) FROM sessions").fetchone()[0], count)
        with sqlite3.connect(user_data) as connection:
            self.assertEqual(connection.execute(
                "SELECT session_key FROM sessions"
            ).fetchall(), [("real-session",)])
        result = self.run_generator("--preset", "empty", "--database", dev_db,
                                    env=env, script=script)
        self.assertEqual(result.returncode, 2)
        self.assertIn("--reset --confirm-reset", result.stderr)

    def test_production_and_unverified_database_paths_are_rejected(self):
        fake_home = self.root / "home"
        fake_home.mkdir()
        env = os.environ.copy()
        env["HOME"] = str(fake_home)
        env.pop("XDG_DATA_HOME", None)
        production = fake_home / ".local/share/focustime/sessions.sqlite3"
        result = self.run_generator("--database", production, env=env)
        self.assertEqual(result.returncode, 2)
        self.assertIn("refusing production", result.stderr)
        self.assertFalse(production.exists())
        foreign = self.root / "foreign.sqlite3"
        with sqlite3.connect(foreign) as connection:
            connection.execute("CREATE TABLE unrelated (id INTEGER)")
        result = self.run_generator(
            "--database", foreign, "--reset", "--confirm-reset"
        )
        self.assertEqual(result.returncode, 2)
        with sqlite3.connect(foreign) as connection:
            self.assertEqual(connection.execute(
                "SELECT name FROM sqlite_master WHERE name = 'unrelated'"
            ).fetchone()[0], "unrelated")


if __name__ == "__main__":
    unittest.main()
