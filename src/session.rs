//! Application-level active-time accounting, independent of SQLite and Rune.

use crate::database::{SessionMode, SessionStatus, SessionWrite};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_KEY: AtomicU64 = AtomicU64::new(1);

/// One in-memory countdown whose durable row is keyed independently of SQLite IDs.
#[derive(Debug)]
struct ActiveSession {
    key: String,
    mode: SessionMode,
    planned_seconds: u32,
    started_at: i64,
    active_before: f64,
    running_since: Option<f64>,
    last_checkpoint: u32,
}

impl ActiveSession {
    fn seconds(&self, clock: f64) -> u32 {
        let current = self
            .running_since
            .map_or(0.0, |start| (clock - start).max(0.0));
        (self.active_before + current)
            .floor()
            .clamp(0.0, self.planned_seconds as f64) as u32
    }
    fn write(&self, clock: f64, unix: i64, status: SessionStatus) -> SessionWrite {
        SessionWrite {
            key: self.key.clone(),
            mode: self.mode,
            planned_seconds: self.planned_seconds,
            active_seconds: self.seconds(clock),
            started_at: self.started_at,
            ended_at: unix.max(self.started_at),
            status,
        }
    }
}

/// Tracks active countdown time across pauses and emits idempotent database writes.
#[derive(Debug, Default)]
pub struct SessionTracker {
    current: Option<ActiveSession>,
}

impl SessionTracker {
    /// Starts a new record, or resumes the existing paused record.
    /// Returns an initial interrupted row only for a new countdown.
    pub fn start(
        &mut self,
        mode: SessionMode,
        planned_seconds: u32,
        clock: f64,
        unix: i64,
    ) -> Option<SessionWrite> {
        if let Some(current) = &mut self.current {
            if current.running_since.is_none() {
                current.running_since = Some(clock);
            }
            return None;
        }
        if planned_seconds == 0 {
            return None;
        }
        // The wall-clock nanoseconds distinguish restarts that reuse a process ID.
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let key = format!(
            "{}-{}-{}-{}",
            std::process::id(),
            unix,
            nonce,
            NEXT_KEY.fetch_add(1, Ordering::Relaxed)
        );
        let current = ActiveSession {
            key,
            mode,
            planned_seconds,
            started_at: unix,
            active_before: 0.0,
            running_since: Some(clock),
            last_checkpoint: 0,
        };
        let write = current.write(clock, unix, SessionStatus::Interrupted);
        self.current = Some(current);
        Some(write)
    }

    /// Freezes active elapsed time and returns a checkpoint when at least one second elapsed.
    pub fn pause(&mut self, clock: f64, unix: i64) -> Option<SessionWrite> {
        let current = self.current.as_mut()?;
        let start = current.running_since.take()?;
        current.active_before += (clock - start).max(0.0);
        let write = current.write(clock, unix, SessionStatus::Interrupted);
        if write.active_seconds > current.last_checkpoint {
            current.last_checkpoint = write.active_seconds;
            Some(write)
        } else {
            None
        }
    }

    /// Returns a monotonic active-time checkpoint for a running session.
    pub fn checkpoint(&mut self, clock: f64, unix: i64) -> Option<SessionWrite> {
        let current = self.current.as_mut()?;
        current.running_since?;
        let write = current.write(clock, unix, SessionStatus::Interrupted);
        if write.active_seconds > current.last_checkpoint {
            current.last_checkpoint = write.active_seconds;
            Some(write)
        } else {
            None
        }
    }

    /// Marks a naturally completed countdown once, counting its full planned time.
    pub fn complete(&mut self, clock: f64, unix: i64) -> Option<SessionWrite> {
        let current = self.current.take()?;
        let mut write = current.write(clock, unix, SessionStatus::Completed);
        write.active_seconds = write.planned_seconds;
        Some(write)
    }

    /// Closes a reset, mode change, or shutdown; callers discard zero-time rows.
    pub fn interrupt(&mut self, clock: f64, unix: i64) -> Option<SessionWrite> {
        let current = self.current.take()?;
        Some(current.write(clock, unix, SessionStatus::Interrupted))
    }

    /// Whether a started session remains active or paused.
    pub fn has_session(&self) -> bool {
        self.current.is_some()
    }
}

/// Current Unix timestamp in whole seconds for durable session events.
pub fn unix_now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |duration| {
            i64::try_from(duration.as_secs()).unwrap_or(i64::MAX)
        })
}
