-- An unclean shutdown can leave a just-started session with no active time.
DELETE FROM sessions WHERE finalized = 0 AND active_seconds = 0;
