//! `WatchSyncState::next_deadline`: when the driver must wake without a message.

use std::time::Instant;

use super::watch_sync_state::WatchSyncState;

impl WatchSyncState {
    /// The retry wait's end, while work waits on it; `None` otherwise (the driver then waits for a message alone).
    pub fn next_deadline(&self) -> Option<Instant> {
        let owed = !self.queued.is_empty() || self.needs_full;
        self.retry_at.filter(|_| owed && !self.stopped)
    }
}
