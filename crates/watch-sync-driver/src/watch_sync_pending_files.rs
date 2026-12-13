//! `WatchSync::pending_files`: the files the index has not caught up with.

use super::{PendingFile, WatchSync};

impl WatchSync {
    /// The fork's `getPendingFiles`, sorted by path: each source file the watcher saw an event for since the last
    /// sync that covered it committed. Tool responses mark results in them stale instead of waiting for the sync.
    /// Emptied by a degrade, the driver's or the watcher's own (`degraded_reason` is the banner then). No I/O.
    pub fn pending_files(&self) -> Vec<PendingFile> {
        self.shared.state.lock().unwrap_or_else(|e| e.into_inner()).pending_files()
    }
}
