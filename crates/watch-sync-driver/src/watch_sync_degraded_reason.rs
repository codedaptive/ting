//! `WatchSync::degraded_reason`: why the index no longer follows edits, if it does not.

use super::WatchSync;

impl WatchSync {
    /// The fork's `getDegradedReason`: the driver's own reason (contention or failures past the budget; kept
    /// through a re-arm until the full catch-up commits), else the watcher's (watch resources exhausted, the folder
    /// gone), else `None`.
    pub fn degraded_reason(&self) -> Option<String> {
        let own = self.shared.state.lock().unwrap_or_else(|e| e.into_inner()).degraded_reason().map(str::to_owned);
        own.or_else(|| self.shared.watcher.lock().unwrap_or_else(|e| e.into_inner()).as_ref()?.degraded_reason())
    }
}
