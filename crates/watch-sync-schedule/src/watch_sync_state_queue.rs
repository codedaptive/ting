//! `WatchSyncState::queue`: a change set from the watcher.

use super::watch_sync_state::WatchSyncState;
use watcher_bursts::ChangeSet;

impl WatchSyncState {
    /// Adds the paths `changes` names (all three lists: the sync settles each from disk) to the next sync, or owes
    /// a full one when it asks for a rescan. A new change set cancels a retry wait, as a new event re-armed the
    /// fork's debounce timer over its retry timer: the watcher has already waited out the debounce. Ignored while
    /// degraded.
    pub fn queue(&mut self, changes: &ChangeSet) {
        if self.stopped {
            return;
        }
        let named = changes.added.iter().chain(&changes.changed).chain(&changes.removed);
        self.queued.extend(named.cloned());
        self.needs_full |= changes.full_rescan;
        self.retry_at = None;
    }
}
