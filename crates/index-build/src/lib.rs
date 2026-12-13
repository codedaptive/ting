//! Discover, extract, resolve and finish a cold build.

mod index_pool_events;
mod index_repo;
mod index_repo_with;
mod index_seams;
mod index_seams_default;
mod parse_budget;
mod rebuild_search_beside;
mod scan_index_paths;

pub use index_repo::index_repo;

#[cfg(feature = "test-support")]
pub mod engine_test_support;

#[cfg(feature = "test-support")]
pub use index_repo_with::index_repo_with;
#[cfg(feature = "test-support")]
pub use index_seams::IndexSeams;
