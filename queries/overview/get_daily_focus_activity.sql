-- Called with each local calendar day's UTC boundaries so zero days are retained by Rust.
SELECT COALESCE(SUM(active_seconds), 0)
FROM sessions
WHERE mode = 'pomodoro' AND started_at >= ?1 AND started_at < ?2;
