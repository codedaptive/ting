//! `WatchSyncState::degrade`: turn auto-sync off.

use super::watch_sync_state::WatchSyncState;

impl WatchSyncState {
    /// The state half of the fork's `degrade` and the `stop` it calls: records `reason` (and whether lock
    /// contention caused it, the one mode a re-arm undoes), stops, and drops the queue, the owed full sync, the
    /// banner set, the retry wait and both streaks. The degrade reason is the banner from now on, and a re-arm
    /// catches up with a full sync. Returns `reason`, for the caller to report.
    pub fn degrade(&mut self, reason: String, by_lock: bool) -> String {
        self.degraded = Some(reason.clone());
        self.degraded_by_lock = by_lock;
        self.recovering = false;
        self.stopped = true;
        self.queued.clear();
        self.needs_full = false;
        self.pending.clear();
        self.retry_at = None;
        self.lock_retries = 0;
        self.failure_retries = 0;
        reason
    }
}
