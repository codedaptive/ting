//! `WatchSyncState::begin`: start the next sync, if one is due.

use std::time::Instant;

use super::in_flight::InFlight;
use super::watch_sync_state::WatchSyncState;
use watcher_bursts::ChangeSet;

/// The fork's `SCOPED_SYNC_MAX_PENDING`: past this many paths a whole-tree reconcile is simpler and comparably fast
/// (a branch checkout names thousands), and it heals anything event coalescing dropped.
pub(super) const SCOPED_SYNC_MAX_PENDING: usize = 500;

impl WatchSyncState {
    /// The fork's `flush` up to the `syncFn` call. `None` when nothing is owed, a sync is running, a retry wait has
    /// not passed `now`, or auto-sync is degraded. Otherwise the change set to sync: the queued paths (in `changed`)
    /// when there are at most `SCOPED_SYNC_MAX_PENDING` and no full sync is owed, else a full rescan, which consumes
    /// the owed full sync and the queue (a full sync started now covers both). `now_ms` stamps the start, against
    /// which `finish` clears the pending files.
    pub fn begin(&mut self, now: Instant, now_ms: i64) -> Option<ChangeSet> {
        if self.stopped || self.in_flight.is_some() || self.retry_at.is_some_and(|at| now < at) {
            return None;
        }
        if self.queued.is_empty() && !self.needs_full {
            return None;
        }
        self.retry_at = None;
        let queued = std::mem::take(&mut self.queued);
        if !self.needs_full && queued.len() <= SCOPED_SYNC_MAX_PENDING {
            let changed = queued.iter().cloned().collect();
            self.in_flight = Some(InFlight { paths: Some(queued), started_ms: now_ms });
            return Some(ChangeSet { changed, ..ChangeSet::default() });
        }
        self.needs_full = false;
        self.in_flight = Some(InFlight { paths: None, started_ms: now_ms });
        Some(ChangeSet { full_rescan: true, ..ChangeSet::default() })
    }
}
