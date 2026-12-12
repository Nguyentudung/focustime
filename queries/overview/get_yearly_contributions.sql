-- Attribute the whole session to its local start date, matching History and Overview.
-- Bounds are local Jan 1 to next Jan 1, converted to Unix seconds by Rust.
SELECT date(started_at, 'unixepoch', 'localtime') AS local_day,
       SUM(active_seconds) AS focus_seconds,
       SUM(CASE WHEN status = 'completed' AND finalized = 1 THEN 1 ELSE 0 END) AS completed_sessions
FROM sessions
WHERE mode = 'pomodoro' AND active_seconds > 0
  AND started_at >= ?1 AND started_at < ?2
GROUP BY local_day
ORDER BY local_day;
