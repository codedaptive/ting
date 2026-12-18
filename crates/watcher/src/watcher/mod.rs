//! The live file watcher, the fork's `src/sync/watcher.ts` without its sync scheduling: watch a root on `notify` with
//! the index's own scope rules, debounce and coalesce bursts, hold them through git operations, recover from
//! overflow and degrade on exhaustion, and hand each burst on as a `ChangeSet`.
//!
//! `FileWatcher` is the handle; `WatchState` is everything its thread owns, one method per file; the rest are the
//! pieces it is made of (the filter, the pending set, the tree walk, the error check).

mod change_set;
mod classify_watch_error;
mod debounce_delay;
mod degrade_reasons;
mod event_filter;
mod event_filter_build;
mod event_filter_classify;
mod event_filter_ignores_dir;
mod event_filter_rebuild;
mod file_watcher;
mod file_watcher_degraded_reason;
mod file_watcher_drop;
mod file_watcher_is_active;
mod file_watcher_scope;
mod file_watcher_start;
mod file_watcher_stop;
mod is_always_ignored;
mod is_in_data_folder;
mod is_scope_file;
mod max_dir_watches;
mod path_verdict;
mod pending_set;
mod pending_set_record;
mod pending_set_take;
mod real_path;
mod relative_path;
mod run_worker;
mod shared_status;
mod walk_watch_tree;
mod watch_error_kind;
mod watch_options;
mod watch_options_default;
mod watch_options_from_env;
mod watch_start_error;
mod watch_state;
mod watch_state_arm_gone_check;
mod watch_state_degrade;
mod watch_state_flush;
mod watch_state_handle_change;
mod watch_state_handle_event;
mod watch_state_handle_path;
mod watch_state_install;
mod watch_state_logical_path;
mod watch_state_new;
mod watch_state_next_deadline;
mod watch_state_refresh_tree;
mod watch_state_schedule_flush;
mod watch_state_schedule_tree_refresh;
mod watch_state_tick;
mod watch_state_unwatch_dir;
mod watch_state_watch_dir;
mod watch_tree;
mod worker_message;
pub use change_set::ChangeSet;
pub use file_watcher::FileWatcher;
pub use is_in_data_folder::is_in_data_folder;
pub use is_scope_file::is_scope_file;
pub use real_path::real_path;
pub use watch_options::WatchOptions;
pub use watch_start_error::WatchStartError;
#[cfg(test)]
mod watcher_test_support;
#[cfg(test)]
mod classify_watch_error_tests;
#[cfg(test)]
mod debounce_delay_tests;
#[cfg(test)]
mod degrade_reasons_tests;
#[cfg(test)]
mod event_filter_build_tests;
#[cfg(test)]
mod event_filter_classify_tests;
#[cfg(test)]
mod event_filter_ignores_dir_tests;
#[cfg(test)]
mod event_filter_rebuild_tests;
#[cfg(test)]
mod file_watcher_degraded_reason_tests;
#[cfg(test)]
mod file_watcher_drop_tests;
#[cfg(test)]
mod file_watcher_is_active_tests;
#[cfg(test)]
mod file_watcher_scope_tests;
#[cfg(test)]
mod file_watcher_start_tests;
#[cfg(test)]
mod file_watcher_stop_tests;
#[cfg(test)]
mod is_always_ignored_tests;
#[cfg(test)]
mod is_in_data_folder_tests;
#[cfg(test)]
mod is_scope_file_tests;
#[cfg(test)]
mod max_dir_watches_tests;
#[cfg(test)]
mod pending_set_record_tests;
#[cfg(test)]
mod pending_set_take_tests;
#[cfg(test)]
mod real_path_tests;
#[cfg(test)]
mod relative_path_tests;
#[cfg(test)]
mod run_worker_tests;
#[cfg(test)]
mod walk_watch_tree_tests;
#[cfg(test)]
mod watch_options_default_tests;
#[cfg(test)]
mod watch_options_from_env_tests;
#[cfg(test)]
mod watch_state_arm_gone_check_tests;
#[cfg(test)]
mod watch_state_degrade_tests;
#[cfg(test)]
mod watch_state_flush_tests;
#[cfg(test)]
mod watch_state_handle_change_tests;
#[cfg(test)]
mod watch_state_handle_event_tests;
#[cfg(test)]
mod watch_state_handle_path_tests;
#[cfg(test)]
mod watch_state_install_tests;
#[cfg(test)]
mod watch_state_logical_path_tests;
#[cfg(test)]
mod watch_state_new_tests;
#[cfg(test)]
mod watch_state_next_deadline_tests;
#[cfg(test)]
mod watch_state_refresh_tree_tests;
#[cfg(test)]
mod watch_state_schedule_flush_tests;
#[cfg(test)]
mod watch_state_schedule_tree_refresh_tests;
#[cfg(test)]
mod watch_state_tick_tests;
#[cfg(test)]
mod watch_state_unwatch_dir_tests;
#[cfg(test)]
mod watch_state_watch_dir_tests;
