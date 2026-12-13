//! Runs a scoped sync against the store and distinguishes contention from other failures.

mod sync_with_store;

pub use sync_with_store::sync_with_store;
use watch_sync_errors::WatchSyncError;
