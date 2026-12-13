//! `WatchSync::is_recovering_from_lock`: re-armed, catch-up not yet committed.

use super::WatchSync;

impl WatchSync {
    /// The fork's `isRecoveringFromLock`: watches are live again after lock contention, but the full sync that
    /// catches up with edits missed while they were off has not committed yet.
    pub fn is_recovering_from_lock(&self) -> bool {
        self.shared.state.lock().unwrap_or_else(|e| e.into_inner()).is_recovering()
    }
}
