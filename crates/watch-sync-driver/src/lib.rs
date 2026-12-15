//! Runs watch-driven syncs on a dedicated thread and owns the live watcher.

mod driver_message;
mod driver_shared;
mod run_driver;
mod start_watcher;
mod sync_runner;
mod watch_sync;
mod watch_sync_degraded_reason;
mod watch_sync_drop;
mod watch_sync_is_active;
mod watch_sync_is_recovering_from_lock;
mod watch_sync_pending_files;
mod watch_sync_rearm_after_lock_contention;
mod watch_sync_start;
mod watch_sync_stop;

#[cfg(feature = "test-support")]
mod watch_sync_push_changes;

pub use sync_runner::SyncRunner;
pub use watch_sync::WatchSync;
use watch_sync_hooks::WatchSyncOptions;
use watch_sync_schedule::PendingFile;
use watch_sync_errors::WatchSyncError;
