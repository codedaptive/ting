//! `WatchSyncState::new`: a healthy driver with nothing pending.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Duration;

use super::watch_sync_state::WatchSyncState;

impl WatchSyncState {
    /// Nothing queued or pending, no failures, not degraded; `debounce` is the watcher's.
    pub fn new(debounce: Duration) -> WatchSyncState {
        WatchSyncState {
            debounce,
            queued: BTreeSet::new(),
            needs_full: false,
            in_flight: None,
            pending: BTreeMap::new(),
            lock_retries: 0,
            failure_retries: 0,
            retry_at: None,
            degraded: None,
            degraded_by_lock: false,
            recovering: false,
            last_rearm: None,
            stopped: false,
        }
    }
}
