//! `WatchSyncState::pending_files`: the banner set, as a list.

use super::watch_sync_state::WatchSyncState;
use super::PendingFile;

impl WatchSyncState {
    /// The fork's `getPendingFiles`, sorted by path: `indexing` when the running sync covers the file (a full sync
    /// covers every file) and began no earlier than its latest event. No I/O.
    pub fn pending_files(&self) -> Vec<PendingFile> {
        self.pending
            .iter()
            .map(|(path, &(first_seen_ms, last_seen_ms))| {
                let indexing = self.in_flight.as_ref().is_some_and(|flight| {
                    flight.started_ms >= last_seen_ms && flight.paths.as_ref().is_none_or(|paths| paths.contains(path))
                });
                PendingFile { path: path.clone(), first_seen_ms, last_seen_ms, indexing }
            })
            .collect()
    }
}
