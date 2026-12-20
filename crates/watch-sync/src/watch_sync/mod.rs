//! Watch-driven sync, the fork's `FileWatcher` sync scheduling (`src/sync/watcher.ts`: `scheduleSync`, `flush`,
//! the retry and degrade paths, `rearmAfterLockContention`, `getPendingFiles`) and its Windows metadata guard
//! (`src/index.ts`'s `isIndexedFileStateCurrent`), over `watcher` and `engine`.
//!
//! `WatchSync` is the handle; `WatchSyncState` is what its driver decides by, one method per file, with time passed
//! in; `run_driver` is the thread that runs the syncs. `SyncRunner` is the seam a host (and a test) gives it.

mod classify_store_error;
mod driver_message;
mod driver_shared;
mod driver_watch_options;
mod in_flight;
mod is_file_state_current;
mod lock_contention_reason;
mod metadata_guard;
mod pending_file;
mod retry_delay;
mod run_driver;
mod start_watcher;
mod sync_failure_reason;
mod sync_runner;
mod sync_with_store;
mod watch_sync;
mod watch_sync_degraded_reason;
mod watch_sync_drop;
mod watch_sync_error;
mod watch_sync_error_message;
mod watch_sync_is_active;
mod watch_sync_is_recovering_from_lock;
mod watch_sync_options;
mod watch_sync_options_default;
mod watch_sync_pending_files;
#[cfg(any(test, feature = "test-support"))]
mod watch_sync_push_changes;
mod watch_sync_rearm_after_lock_contention;
mod watch_sync_start;
mod watch_sync_state;
mod watch_sync_state_begin;
mod watch_sync_state_degrade;
mod watch_sync_state_finish;
mod watch_sync_state_new;
mod watch_sync_state_next_deadline;
mod watch_sync_state_pending_files;
mod watch_sync_state_queue;
mod watch_sync_state_rearm;
mod watch_sync_state_rearmed;
mod watch_sync_state_see;
mod watch_sync_stop;
pub use retry_delay::retry_delay;
pub use classify_store_error::classify_store_error;
pub use is_file_state_current::is_file_state_current;
pub use pending_file::PendingFile;
pub use sync_runner::SyncRunner;
pub use sync_with_store::sync_with_store;
pub use watch_sync::WatchSync;
pub use watch_sync_error::WatchSyncError;
pub use watch_sync_options::WatchSyncOptions;
#[cfg(test)]
mod watch_sync_test_support;
#[cfg(test)]
mod is_file_state_current_tests;
#[cfg(test)]
mod lock_contention_reason_tests;
#[cfg(test)]
mod retry_delay_tests;
#[cfg(test)]
mod sync_failure_reason_tests;
#[cfg(test)]
mod watch_sync_error_message_tests;
#[cfg(test)]
mod watch_sync_options_default_tests;
#[cfg(test)]
mod watch_sync_state_begin_tests;
#[cfg(test)]
mod watch_sync_state_degrade_tests;
#[cfg(test)]
mod watch_sync_state_finish_tests;
#[cfg(test)]
mod watch_sync_state_new_tests;
#[cfg(test)]
mod watch_sync_state_next_deadline_tests;
#[cfg(test)]
mod watch_sync_state_pending_files_tests;
#[cfg(test)]
mod watch_sync_state_queue_tests;
#[cfg(test)]
mod watch_sync_state_rearm_tests;
#[cfg(test)]
mod watch_sync_state_rearmed_tests;
#[cfg(test)]
mod watch_sync_state_see_tests;
