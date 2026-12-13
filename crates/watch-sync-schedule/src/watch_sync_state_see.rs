//! `WatchSyncState::see`: a source file's event, as the watcher reports it.

use super::watch_sync_state::WatchSyncState;

impl WatchSyncState {
    /// Marks `rel` pending at `now_ms`, keeping its first-seen time. Called on the watcher's thread at the event,
    /// before the debounce, so a banner shows the file stale at once. Ignored while degraded: the degrade reason is
    /// the banner then, and the catch-up after a re-arm is a full sync.
    pub fn see(&mut self, rel: &str, now_ms: i64) {
        if self.stopped {
            return;
        }
        let entry = self.pending.entry(rel.to_string()).or_insert((now_ms, now_ms));
        entry.1 = now_ms;
    }
}
