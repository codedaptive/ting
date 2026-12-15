//! `WatchSyncOptions`: how a `WatchSync` is set up.

use std::sync::Arc;
use std::time::Instant;

use super::WatchSyncError;
use shared_model::FileRecord;
use index_data::SyncResult;
use resolve_store_results::StoreResolution;
use watcher_policy::WatchOptions;

/// The fork's `WatchOptions` sync callbacks and its metadata guard, around the watcher's own options.
#[derive(Clone)]
pub struct WatchSyncOptions {
    /// The watcher's options. Its `on_degraded` also hears the driver's degrades (contention or failures past the
    /// budget); its `on_seen` and `is_unchanged` are the driver's own and are replaced.
    pub watch: WatchOptions,
    /// The index's record of a root-relative path, for the unchanged-metadata guard. `None`: no guard.
    pub indexed_record: Option<Arc<dyn Fn(&str) -> Option<FileRecord> + Send + Sync>>,
    /// Whether to drop events whose file still matches its record (`is_file_state_current`). Default: on Windows
    /// only, as the fork, whose change stream reports last-access updates; elsewhere an event means a write.
    pub metadata_guard: bool,
    /// The clock the re-arm cooldown reads; tests can hold it while driving contention. Default: `Instant::now`.
    pub rearm_clock: Arc<dyn Fn() -> Instant + Send + Sync>,
    /// After each sync that committed, on the driver's thread.
    pub on_synced: Option<Arc<dyn Fn(&SyncResult<StoreResolution>) + Send + Sync>>,
    /// After each failed sync that was not contention (a held lock is neither an error nor a completion).
    pub on_sync_error: Option<Arc<dyn Fn(&WatchSyncError) + Send + Sync>>,
}
