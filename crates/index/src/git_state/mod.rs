//! Git state: which commit the index was last brought up to date at, and which uncommitted paths it holds, kept in
//! the store's metadata as the fork keeps them (`beginGitIndexState`, `finishGitIndexState`, `indexedDirtyPaths` in
//! `src/extraction/index.ts`). A build and a sync record it around their writes; the git fast path of a later change
//! check reads it. Beside them sit the build stamp's keys (`INDEXED_WITH_VERSION_KEY`,
//! `INDEXED_WITH_EXTRACTION_VERSION_KEY`) and the scope digest's key (`SCOPE_DIGEST_KEY`, server spec rule 11): not git
//! state, but metadata a full index writes in the same place.

mod begin_git_index_state;
mod clear_git_index_state;
mod finish_git_index_state;
mod git_changed_paths;
mod git_index_snapshot;
mod indexed_at_commit_key;
mod indexed_dirty_paths;
mod indexed_dirty_paths_key;
mod indexed_with_extraction_version_key;
mod indexed_with_version_key;
mod scope_digest_key;
pub use begin_git_index_state::begin_git_index_state;
pub use clear_git_index_state::clear_git_index_state;
pub use finish_git_index_state::finish_git_index_state;
pub use git_changed_paths::git_changed_paths;
pub use git_index_snapshot::GitIndexSnapshot;
pub use indexed_at_commit_key::INDEXED_AT_COMMIT_KEY;
pub use indexed_dirty_paths::indexed_dirty_paths;
pub use indexed_dirty_paths_key::INDEXED_DIRTY_PATHS_KEY;
pub use indexed_with_extraction_version_key::INDEXED_WITH_EXTRACTION_VERSION_KEY;
pub use indexed_with_version_key::INDEXED_WITH_VERSION_KEY;
pub use scope_digest_key::SCOPE_DIGEST_KEY;
