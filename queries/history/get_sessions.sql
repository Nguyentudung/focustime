SELECT id, mode, planned_seconds, active_seconds, started_at, ended_at, status
FROM sessions
WHERE (active_seconds > 0 OR status = 'completed')
  AND (?1 IS NULL OR started_at >= ?1)
  AND (?2 IS NULL OR started_at < ?2)
ORDER BY started_at DESC, id DESC
LIMIT ?3 OFFSET ?4;
