//! Runs the live file watcher and delivers coalesced changes on its own thread.

mod file_watcher;
mod file_watcher_degraded_reason;
mod file_watcher_drop;
mod file_watcher_is_active;
mod file_watcher_scope;
mod file_watcher_start;
mod file_watcher_stop;

pub use file_watcher::FileWatcher;
use watcher_events::{SharedStatus, WatchStartError, WatchState};
use watcher_bursts::ChangeSet;
use watcher_policy::WatchOptions;
