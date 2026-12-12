INSERT INTO sessions (session_key, mode, planned_seconds, active_seconds, started_at, ended_at, status)
VALUES (?1, ?2, ?3, 0, ?4, ?4, 'interrupted')
ON CONFLICT(session_key) DO NOTHING;
