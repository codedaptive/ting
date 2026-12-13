//! Builds the project scan scope and finds the folders that need watches.

mod event_filter;
mod event_filter_build;
mod event_filter_classify;
mod event_filter_ignores_dir;
mod event_filter_rebuild;
mod is_always_ignored;
mod is_in_data_folder;
mod is_scope_file;
mod path_verdict;
mod relative_path;
mod walk_watch_tree;
mod watch_tree;

pub mod project_index;
pub use event_filter::EventFilter;
pub use is_in_data_folder::is_in_data_folder;
pub use is_scope_file::{is_scope_file, GIT_INFO_EXCLUDE};
pub use path_verdict::PathVerdict;
pub use relative_path::relative_path;
pub use walk_watch_tree::walk_watch_tree;
pub use watch_tree::WatchTree;
