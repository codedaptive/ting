//! Schedules watch syncs, tracks stale paths and backs off after failures.

mod in_flight;
mod pending_file;
mod retry_delay;
mod lock_contention_reason;
mod sync_failure_reason;
mod watch_sync_state;
mod watch_sync_state_begin;
mod watch_sync_state_degrade;
mod watch_sync_state_finish;
mod watch_sync_state_new;
mod watch_sync_state_next_deadline;
mod watch_sync_state_pending_files;
mod watch_sync_state_queue;
mod watch_sync_state_rearm;
mod watch_sync_state_see;

pub use pending_file::PendingFile;
pub use retry_delay::retry_delay;
pub use watch_sync_errors::WatchSyncError;
pub use watch_sync_state::WatchSyncState;
