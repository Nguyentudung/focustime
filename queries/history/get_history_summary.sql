SELECT COALESCE(SUM(active_seconds), 0),
       COALESCE(SUM(CASE WHEN mode = 'pomodoro' AND status = 'completed' THEN 1 ELSE 0 END), 0)
FROM sessions
WHERE (active_seconds > 0 OR status = 'completed')
  AND (?1 IS NULL OR started_at >= ?1)
  AND (?2 IS NULL OR started_at < ?2);
