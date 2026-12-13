//! `WatchSync::is_active`: whether edits are being followed now.

use super::WatchSync;

impl WatchSync {
    /// True while the watcher runs and the driver has not degraded. During a re-arm's catch-up it is active while
    /// `degraded_reason` still says why the index may be stale.
    pub fn is_active(&self) -> bool {
        let stopped = self.shared.state.lock().unwrap_or_else(|e| e.into_inner()).is_stopped();
        !stopped && self.shared.watcher.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|w| w.is_active())
    }
}
