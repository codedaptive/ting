//! `WatchSyncOptions`' default.

use std::sync::Arc;
use std::time::Instant;

use super::WatchSyncOptions;
use watcher_policy::WatchOptions;

impl Default for WatchSyncOptions {
    /// The watcher's defaults, the metadata guard switched on for Windows only (it takes effect once a record
    /// lookup is given; there is none by default), no callbacks.
    fn default() -> WatchSyncOptions {
        WatchSyncOptions {
            watch: WatchOptions::default(),
            indexed_record: None,
            metadata_guard: cfg!(windows),
            rearm_clock: Arc::new(Instant::now),
            on_synced: None,
            on_sync_error: None,
        }
    }
}
