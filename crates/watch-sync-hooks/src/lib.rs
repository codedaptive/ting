//! Connects watcher callbacks to sync scheduling and filters unchanged metadata.

mod watch_sync_options;
mod watch_sync_options_default;
mod driver_watch_options;

pub use watch_sync_options::WatchSyncOptions;
pub use driver_watch_options::driver_watch_options;
use watch_sync_schedule::WatchSyncError;
