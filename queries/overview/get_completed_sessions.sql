SELECT COUNT(*)
FROM sessions
WHERE mode = 'pomodoro' AND status = 'completed'
  AND started_at >= ?1 AND started_at < ?2;
