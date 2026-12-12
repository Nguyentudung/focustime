//! Background SQLite connection and nonblocking UI message channel.

use super::{
    SessionWrite,
    connection::Database,
    date::DateRange,
    history::{self, HistoryPage},
    overview::{self, Overview},
};
use chrono::NaiveDate;
use std::{
    path::PathBuf,
    sync::mpsc::{self, Receiver, Sender},
    thread::{self, JoinHandle},
};

enum Command {
    Insert(SessionWrite),
    Checkpoint(SessionWrite),
    Finish(SessionWrite),
    Discard(String),
    History {
        range: DateRange,
        today: NaiveDate,
        offset: usize,
        generation: u64,
    },
    Overview {
        today: NaiveDate,
    },
    Shutdown,
}

/// Completion messages consumed by `State::poll_database` on Rune's thread.
pub enum Event {
    /// Schema initialization succeeded.
    Ready,
    /// The database is unavailable for this process.
    Unavailable(String),
    /// A session write failed; existing data remains available.
    WriteError(String),
    /// A requested History page, or its query error.
    History {
        /// Filter generation used to ignore stale results.
        generation: u64,
        /// Offset of the returned page.
        offset: usize,
        /// Data or query failure.
        result: Result<HistoryPage, String>,
    },
    /// A requested Overview snapshot, or its query error.
    Overview(Result<Overview, String>),
}

/// Sends database work off the UI thread and receives read-model snapshots.
pub struct DatabaseClient {
    sender: Sender<Command>,
    receiver: Receiver<Event>,
    thread: Option<JoinHandle<()>>,
    pending: usize,
}

impl DatabaseClient {
    /// Starts a worker for the platform's application data database.
    ///
    /// # Errors
    /// Returns an error only if the worker thread cannot be spawned.
    pub fn start_user() -> std::io::Result<Self> {
        Self::start(super::connection::user_path().map_err(std::io::Error::other)?)
    }

    /// Starts a worker for a specific database path, useful to isolated tests.
    ///
    /// # Errors
    /// Returns an error if the worker thread cannot be spawned.
    pub fn start(path: PathBuf) -> std::io::Result<Self> {
        let (sender, commands) = mpsc::channel();
        let (events, receiver) = mpsc::channel();
        let thread = thread::Builder::new()
            .name("focustime-db".into())
            .spawn(move || run(path, commands, events))?;
        Ok(Self {
            sender,
            receiver,
            thread: Some(thread),
            pending: 1,
        })
    }

    /// Returns completed work without waiting for SQLite.
    pub fn drain(&mut self) -> Vec<Event> {
        let mut events = Vec::new();
        while let Ok(event) = self.receiver.try_recv() {
            if matches!(
                event,
                Event::Ready | Event::Unavailable(_) | Event::History { .. } | Event::Overview(_)
            ) {
                self.pending = self.pending.saturating_sub(1);
            }
            events.push(event);
        }
        events
    }

    /// Whether Rune should schedule another short wake for a pending read.
    pub fn has_pending(&self) -> bool {
        self.pending > 0
    }

    /// Enqueues the initial durable row.
    pub fn insert(&self, write: SessionWrite) -> Result<(), String> {
        self.send(Command::Insert(write))
    }
    /// Enqueues a monotonic active-time checkpoint.
    pub fn checkpoint(&self, write: SessionWrite) -> Result<(), String> {
        self.send(Command::Checkpoint(write))
    }
    /// Enqueues the final outcome.
    pub fn finish(&self, write: SessionWrite) -> Result<(), String> {
        self.send(Command::Finish(write))
    }
    /// Removes a zero-time initial row after an immediate reset or shutdown.
    pub fn discard(&self, key: String) -> Result<(), String> {
        self.send(Command::Discard(key))
    }
    /// Requests a page of filtered History entries.
    pub fn history(
        &mut self,
        range: DateRange,
        today: NaiveDate,
        offset: usize,
        generation: u64,
    ) -> Result<(), String> {
        self.send(Command::History {
            range,
            today,
            offset,
            generation,
        })?;
        self.pending += 1;
        Ok(())
    }
    /// Requests the current seven-day Overview.
    pub fn overview(&mut self, today: NaiveDate) -> Result<(), String> {
        self.send(Command::Overview { today })?;
        self.pending += 1;
        Ok(())
    }

    fn send(&self, command: Command) -> Result<(), String> {
        self.sender
            .send(command)
            .map_err(|_| "database worker stopped".to_owned())
    }
}

impl Drop for DatabaseClient {
    fn drop(&mut self) {
        let _ = self.sender.send(Command::Shutdown);
        // Shutdown is ordered after all queued session writes. Waiting is limited
        // to process teardown, never a Rune render or interaction callback.
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

fn run(path: PathBuf, commands: Receiver<Command>, events: Sender<Event>) {
    let database = match Database::open(&path).and_then(|database| {
        history::prune_empty(&database)?;
        Ok(database)
    }) {
        Ok(value) => {
            let _ = events.send(Event::Ready);
            value
        }
        Err(error) => {
            let _ = events.send(Event::Unavailable(error.to_string()));
            return;
        }
    };
    while let Ok(command) = commands.recv() {
        let outcome = match command {
            Command::Insert(write) => history::insert(&database, &write).map(|_| ()),
            Command::Checkpoint(write) => history::checkpoint(&database, &write).map(|_| ()),
            Command::Finish(write) => history::finish(&database, &write).map(|_| ()),
            Command::Discard(key) => history::discard(&database, &key).map(|_| ()),
            Command::History {
                range,
                today,
                offset,
                generation,
            } => {
                let result = history::get_page(&database, range, today, offset)
                    .map_err(|error| error.to_string());
                let _ = events.send(Event::History {
                    generation,
                    offset,
                    result,
                });
                continue;
            }
            Command::Overview { today } => {
                let result = overview::get(&database, today).map_err(|error| error.to_string());
                let _ = events.send(Event::Overview(result));
                continue;
            }
            Command::Shutdown => break,
        };
        if let Err(error) = outcome {
            let _ = events.send(Event::WriteError(error.to_string()));
        }
    }
}
