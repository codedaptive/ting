//! `WatchSyncState::rearm`: whether a re-arm after lock contention may restart the watcher now.

use std::time::{Duration, Instant};

use super::watch_sync_state::WatchSyncState;

/// The fork's `LOCK_REARM_COOLDOWN_MS`: a failed re-arm must not turn frequent tool calls into a lock-polling loop.
pub(super) const LOCK_REARM_COOLDOWN: Duration = Duration::from_secs(30);

impl WatchSyncState {
    /// Only when auto-sync is off because of lock contention (resource exhaustion and deterministic failures are
    /// never retried this way) and no re-arm was tried in the last `LOCK_REARM_COOLDOWN`. A yes counts as a try,
    /// whether the restart then works or not; `rearmed` records one that did.
    pub fn rearm(&mut self, now: Instant) -> bool {
        if !self.stopped || !self.degraded_by_lock {
            return false;
        }
        if self.last_rearm.is_some_and(|at| now.duration_since(at) < LOCK_REARM_COOLDOWN) {
            return false;
        }
        self.last_rearm = Some(now);
        true
    }
}

impl WatchSyncState {
    /// Auto-sync runs again and owes a full catch-up of what changed while it was off. The degrade reason stays (the
    /// whole-index stale banner) until that catch-up commits (see `finish`).
    pub fn rearmed(&mut self) {
        self.stopped = false;
        self.degraded_by_lock = false;
        self.recovering = true;
        self.needs_full = true;
    }
}
