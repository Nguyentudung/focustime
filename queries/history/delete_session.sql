DELETE FROM sessions WHERE session_key = ?1 AND finalized = 0 AND active_seconds = 0;
