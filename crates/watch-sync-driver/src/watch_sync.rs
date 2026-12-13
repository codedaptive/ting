//! `WatchSync`: the live watcher joined to the sync engine.

use std::sync::Arc;
use std::thread::JoinHandle;

use super::driver_shared::DriverShared;

/// The fork's `FileWatcher` sync scheduling, over Tessera's `FileWatcher`: each change set the watcher hands on
/// runs the `SyncRunner` on a thread of its own, so events keep arriving while it runs. The runner is given the
/// named paths, or a full rescan for a rescan request or more than 500 paths; `sync_with_store` turns those into
/// `sync_paths` and a whole-tree `sync_repo`. Files are pending from their first event until a sync
/// that covers them commits. A failed sync is retried with exponential backoff; past the budget auto-sync
/// degrades with the fork's text, and after lock contention `rearm_after_lock_contention` brings it back.
/// Stopping (or dropping) the handle ends the watcher and the driver.
pub struct WatchSync {
    pub(super) shared: Arc<DriverShared>,
    pub(super) driver: Option<JoinHandle<()>>,
}
