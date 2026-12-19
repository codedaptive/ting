mod begin_git_index_state;
mod clear_git_index_state;
mod finish_git_index_state;
mod git_changed_paths;
mod git_index_snapshot;
mod indexed_at_commit_key;
mod indexed_with_extraction_version_key;
mod indexed_with_version_key;
mod scope_digest_key;
pub use begin_git_index_state::begin_git_index_state;
pub use clear_git_index_state::clear_git_index_state;
pub use finish_git_index_state::finish_git_index_state;
pub use git_changed_paths::git_changed_paths;
pub use git_index_snapshot::GitIndexSnapshot;
pub use indexed_at_commit_key::INDEXED_AT_COMMIT_KEY;
pub use ::repo_state::{indexed_dirty_paths, INDEXED_DIRTY_PATHS_KEY};
pub use indexed_with_extraction_version_key::INDEXED_WITH_EXTRACTION_VERSION_KEY;
pub use indexed_with_version_key::INDEXED_WITH_VERSION_KEY;
pub use scope_digest_key::SCOPE_DIGEST_KEY;
#[cfg(test)]
mod git_state_test_support;
#[cfg(test)]
mod begin_git_index_state_tests;
#[cfg(test)]
mod clear_git_index_state_tests;
#[cfg(test)]
mod finish_git_index_state_tests;
#[cfg(test)]
mod git_changed_paths_tests;
