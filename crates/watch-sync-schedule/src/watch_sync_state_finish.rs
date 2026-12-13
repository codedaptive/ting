//! `WatchSyncState::finish`: settle the sync `begin` started.

use std::time::Instant;

use super::retry_delay::retry_delay;
use super::lock_contention_reason::lock_contention_reason;
use super::sync_failure_reason::sync_failure_reason;
use super::watch_sync_state::WatchSyncState;
use super::WatchSyncError;

/// The fork's `MAX_LOCK_RETRIES`: brief contention (another writer for a few cycles) stays under it; a long-lived
/// external writer crosses it.
pub(super) const MAX_LOCK_RETRIES: u32 = 5;
/// The fork's `MAX_SYNC_FAILURE_RETRIES`: a deterministic failure recurs every cycle, so it must not retry forever
/// while the auto-update guarantee is silently dead; a transient one recovers within the budget.
pub(super) const MAX_SYNC_FAILURE_RETRIES: u32 = 5;

impl WatchSyncState {
    /// The rest of the fork's `flush`, for a run that ended at `now` with `error` (`None`: it committed).
    ///
    /// Committed: both failure streaks reset; pending files the run covered whose latest event is no later than its
    /// start leave the banner set (an event during the run may or may not have been read, so it stays for the
    /// follow-up: shown stale when fresh costs one extra read, shown fresh when stale misleads); a full sync after a
    /// re-arm, with no new full sync owed, ends the recovery and clears the degrade reason.
    ///
    /// Failed: nothing it covered leaves the banner set, its paths go back on the queue (a full sync is owed again),
    /// and the streak of its mode grows (`NotHeld` counts as a plain failure; a plain failure also resets the
    /// contention streak, as the fork's does: it is not contention). Past its budget the driver degrades and the
    /// reason is returned; otherwise the next try waits `retry_delay` of the larger streak.
    pub fn finish(&mut self, error: Option<&WatchSyncError>, now: Instant) -> Option<String> {
        let flight = self.in_flight.take()?;
        let Some(error) = error else {
            if self.recovering && flight.paths.is_none() && !self.needs_full {
                self.recovering = false;
                self.degraded = None;
            }
            self.lock_retries = 0;
            self.failure_retries = 0;
            let covered = |path: &String| flight.paths.as_ref().is_none_or(|paths| paths.contains(path));
            self.pending.retain(|path, &mut (_, last)| last > flight.started_ms || !covered(path));
            return None;
        };
        match flight.paths {
            Some(paths) => self.queued.extend(paths),
            None => self.needs_full = true,
        }
        match error {
            WatchSyncError::LockUnavailable(_) => {
                self.lock_retries += 1;
                if self.lock_retries > MAX_LOCK_RETRIES {
                    return Some(self.degrade(lock_contention_reason(), true));
                }
            }
            WatchSyncError::Failed(message) | WatchSyncError::NotHeld(message) => {
                self.lock_retries = 0;
                self.failure_retries += 1;
                if self.failure_retries > MAX_SYNC_FAILURE_RETRIES {
                    return Some(self.degrade(sync_failure_reason(self.failure_retries, message), false));
                }
            }
        }
        let retries = self.lock_retries.max(self.failure_retries);
        self.retry_at = Some(now + retry_delay(self.debounce, retries));
        None
    }
}
