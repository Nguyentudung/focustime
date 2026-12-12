SELECT id, mode, planned_seconds, active_seconds, started_at, ended_at, status
FROM sessions
WHERE id = ?1;
