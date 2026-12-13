//! Decides when to watch a project and how long to debounce edits.

mod watch_options;
mod watch_options_default;
mod watch_options_from_env;
mod max_dir_watches;

mod policy;
pub use policy::*;
pub use watch_options::WatchOptions;
pub use max_dir_watches::max_dir_watches;
