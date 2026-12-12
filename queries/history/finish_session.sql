UPDATE sessions
SET active_seconds = ?2, ended_at = ?3, status = ?4, finalized = 1
WHERE session_key = ?1 AND finalized = 0 AND active_seconds <= ?2;
