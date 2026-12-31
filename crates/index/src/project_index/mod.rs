//! Project-level index operations shared by builder jobs and one-shot callers; locks remain caller-owned.

mod build_beside;
#[cfg(test)]
mod build_beside_tests;
mod clear_rebuild_folder;
#[cfg(test)]
mod clear_rebuild_folder_tests;
mod kept_entry_message;
mod kept_rebuild_store_names;
mod kept_rebuild_stores;
mod build_project_index;
mod build_project_index_seamed;
#[cfg(any(test, feature = "test-support"))]
mod build_project_index_with_memory;
mod cold_build_files_per_batch;
pub mod compact_search;
mod discard_project_index;
mod files_per_batch_or_cold;
pub mod open_hold_search;
mod path_scope_in;
mod project_index_error;
mod project_index_error_display;
mod project_index_error_source;
pub mod settle_search;
mod sync_project_index;
pub mod sync_project_with_store;
mod sync_project_with_store_counted;
mod update_index_error_log;
#[cfg(any(test, feature = "test-support"))]
pub use build_project_index_with_memory::build_project_index_with_memory;
pub use build_beside::build_beside;
pub use clear_rebuild_folder::clear_rebuild_folder;
pub use build_project_index::build_project_index;
pub use cold_build_files_per_batch::COLD_BUILD_FILES_PER_BATCH;
pub use compact_search::compact_search;
pub use discard_project_index::discard_project_index;
pub use files_per_batch_or_cold::files_per_batch_or_cold;
pub use open_hold_search::open_hold_search;
pub use path_scope_in::path_scope_in;
pub use project_index_error::ProjectIndexError;
pub use settle_search::settle_search;
pub use sync_project_index::sync_project_index;
pub use sync_project_with_store::sync_project_with_store;
pub(crate) use sync_project_with_store_counted::sync_project_with_store_counted;
pub use update_index_error_log::update_index_error_log;
#[cfg(test)]
mod cold_build_files_per_batch_tests;
#[cfg(test)]
mod files_per_batch_or_cold_tests;
#[cfg(test)]
mod project_index_error_display_tests;
#[cfg(test)]
mod project_index_error_source_tests;
#[cfg(test)]
mod update_index_error_log_tests;
