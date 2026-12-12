SELECT mode, COALESCE(SUM(active_seconds), 0)
FROM sessions
WHERE started_at >= ?1 AND started_at < ?2
GROUP BY mode;
