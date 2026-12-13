//! Handles filesystem notifications, deadlines and failures on the worker thread.

mod classify_watch_error;
mod degrade_reasons;
mod shared_status;
mod watch_error_kind;
mod watch_start_error;
mod watch_state;
mod watch_state_degrade;
mod watch_state_flush;
mod watch_state_handle_change;
mod watch_state_handle_event;
mod watch_state_handle_path;
mod watch_state_install;
mod watch_state_new;
mod watch_state_refresh_tree;
mod deadlines;
mod watch_state_tick;
mod watch_state_watch_dir;

pub use shared_status::SharedStatus;
pub use watch_start_error::WatchStartError;
pub use watch_state::WatchState;
use watcher_bursts::ChangeSet;
use watcher_policy::WatchOptions;
