//! Classify watch sync failures so the driver retries contention quietly.

mod classify_store_error;
mod watch_sync_error;

pub use classify_store_error::classify_store_error;
pub use watch_sync_error::WatchSyncError;
