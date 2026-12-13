//! Index building, incremental synchronization and overlay maintenance.

pub use index_overlay as overlay;
pub use index_project as project_index;

/// Incremental synchronization of an index with its tree.
pub mod engine {
    #[cfg(feature = "test-support")]
    pub use index_build::engine_test_support;
    pub use index_changes::ScopeVerdict;
    pub use index_engine::{sync_paths, sync_repo};
    pub use index_sync::SyncResult;
}
pub use index_build::index_repo;
pub use index_changes::ScopeVerdict;
pub use index_engine::{sync_paths, sync_repo};
pub use index_extract::{extract_one, kernel_error_entry, write_bundles, FileBundle, FileOutcome};
#[cfg(feature = "test-support")]
pub use index_frameworks::DetectionContext;
pub use index_git::{
    begin_git_index_state, clear_git_index_state, finish_git_index_state, git_changed_paths, indexed_dirty_paths,
    GitIndexSnapshot, INDEXED_AT_COMMIT_KEY, INDEXED_DIRTY_PATHS_KEY, INDEXED_WITH_EXTRACTION_VERSION_KEY,
    INDEXED_WITH_VERSION_KEY, SCOPE_DIGEST_KEY,
};
pub use index_hooks::{
    install_git_sync_hook_vcs, install_sync_hook_in, is_git_repo_vcs, is_sync_hook_installed_vcs,
    remove_git_sync_hook_vcs, remove_sync_hook_in, sync_hook_installed_in, GitHookName, GitHookResult,
    DEFAULT_SYNC_HOOKS,
};
pub use index_pool::{effective_resolve_workers, read_pool_machine, PoolMachine};
pub use index_project::{
    build_project_index, compact_search, discard_project_index, open_hold_search, path_scope_in, settle_search,
    sync_project_index, sync_project_with_store, update_index_error_log, ProjectIndexError, COLD_BUILD_FILES_PER_BATCH,
};
pub use index_search::{discard_index, is_sink_warning, store_nodes, NoSearchSink, RecordingSearchSink, SinkCall};
pub use index_status::{
    index_state_value, read_index_build_facts, read_index_status_facts, FrameworkChanges, IndexBuildFacts, IndexState,
    IndexStatusFacts, FRAMEWORKS_AT_INDEX_KEY, FRAMEWORKS_SINCE_INDEX_KEY, INDEX_STATE_KEY,
    NOT_INDEXED_IGNORED_DATA_KEY, NOT_INDEXED_IGNORED_PATHS_KEY, NOT_INDEXED_PASSED_OVER_DATA_KEY,
    NOT_INDEXED_PASSED_OVER_KEY, RESOLVER_FRAMEWORKS_AT_INDEX_KEY,
};
pub use index_sync::SyncResult;
pub use index_types::{
    new_index_result, now_ms, IndexOptions, IndexPhase, IndexProgress, IndexResult, IndexTimings, ResolutionOutcome,
    UnsupportedExtensionCount,
};
pub use index_workers::run_extraction_pool;

#[cfg(feature = "test-support")]
pub use engine::engine_test_support;
