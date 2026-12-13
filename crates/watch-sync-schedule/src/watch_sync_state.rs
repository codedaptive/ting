//! `WatchSyncState`: what the watch-to-sync driver decides by.

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use super::in_flight::InFlight;

/// The fork's `FileWatcher` sync fields, without the watching: driven by `see`, `queue`, `begin`, `finish` and
/// `rearm` with the time passed in, so unit tests step through retries, backoff and cooldowns without waiting.
/// Shared between the driver thread, the watcher's thread (`see`) and the handle, behind one mutex that no one holds
/// across a sync or a watcher start.
#[derive(Debug)]
pub struct WatchSyncState {
    /// The watcher's debounce: the base of the retry backoff.
    pub(super) debounce: Duration,
    /// Paths the watcher's change sets named that no committed sync has covered yet.
    pub(super) queued: BTreeSet<String>,
    /// A full sync is owed: a change set asked for a rescan, a full sync failed, or a re-arm needs a catch-up.
    pub(super) needs_full: bool,
    pub(super) in_flight: Option<InFlight>,
    /// The banner set: each path's first and latest event, wall-clock milliseconds.
    pub(super) pending: BTreeMap<String, (i64, i64)>,
    pub(super) lock_retries: u32,
    pub(super) failure_retries: u32,
    /// After a failure, no sync starts before this.
    pub(super) retry_at: Option<Instant>,
    /// The degrade reason: set while auto-sync is off, and kept through a re-arm until the full catch-up commits, so
    /// the whole-index stale banner stays up.
    pub(super) degraded: Option<String>,
    /// The degrade came from lock contention, the one a re-arm may undo.
    pub(super) degraded_by_lock: bool,
    /// Re-armed: watches are live again, the full catch-up has not committed yet.
    pub(super) recovering: bool,
    /// When the last re-arm was tried, for its cooldown.
    pub(super) last_rearm: Option<Instant>,
    /// Auto-sync is off (degraded); nothing starts until a re-arm.
    pub(super) stopped: bool,
}

impl WatchSyncState {
    /// Stop permanently, keeping any stale-index warning readable.
    pub fn stop(&mut self) {
        self.stopped = true;
        self.degraded_by_lock = false;
    }

    /// The driver runs while healthy or catching up after contention.
    pub fn is_stopped(&self) -> bool {
        self.stopped
    }

    /// Whether a rearmed watcher still owes its catch-up.
    pub fn is_recovering(&self) -> bool {
        self.recovering
    }

    /// The warning kept until a full catch-up commits.
    pub fn degraded_reason(&self) -> Option<&str> {
        self.degraded.as_deref()
    }

    /// A watcher that gave up dropped its burst. No sync can clear those stale paths.
    pub fn clear_pending(&mut self) {
        self.pending.clear();
    }
}
