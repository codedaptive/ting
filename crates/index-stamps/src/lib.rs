//! Record discovery counts, build versions and completion state.

mod finish_index_build;
mod not_indexed_pairs;
mod not_indexed_removed_keys;
mod stamp_frameworks;
mod stamp_index_build;
mod stamp_index_state;
mod stamp_indexed_frameworks;
mod stamp_module_config_snapshot;
mod summarize_scan_skips;

pub use finish_index_build::finish_index_build;
pub use not_indexed_pairs::not_indexed_pairs;
pub use not_indexed_removed_keys::NOT_INDEXED_REMOVED_KEYS;
pub use stamp_index_state::stamp_index_state;
pub use summarize_scan_skips::summarize_scan_skips;
