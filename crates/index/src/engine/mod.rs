//! Engine: incremental sync of an index with its tree, from the fork's `ExtractionOrchestrator.sync` and its
//! helpers (`src/extraction/index.ts`). Whole-tree syncs (`sync_repo`) heal wiped zero-node rows before loading
//! tracked records, and a fold (`fold_start`) heals them before its sync. Reconciles of the whole tree or the paths a change set names (`sync_paths`) pre-filter by size
//! and nonzero whole-ms mtime, then compare content hashes; a matching hash under a new stat refreshes only the stat.
//! Tracked grammar-load failures bypass both shortcuts and are re-extracted even when their bytes match.
//! Removed files' rows are deleted and
//! other files' edges into them resurrected as references; added and modified files are extracted and written with
//! the cold build's pieces, other files' edges into them moved onto the new nodes, each file's old rows deleted in
//! the transaction that writes its new ones; the changed files' pending references are resolved with the cold
//! build's resolution step, then other files' edges into names whose definitions the sync added or removed, and the
//! parked references under those names, are reopened, and every reference still pending is resolved; the search
//! sidecar gets one batch after the store's commits. The status counts share one tracked-first,
//! full-content scan without index-record writes or healing (SQLite may still create WAL/shared-memory files).
//! `changes_since_index` shares pending work per lexically resolved root within the first caller's time bound;
//! `count_changes_since_index` runs inline on the caller's thread and reader without a bound or worker slot.
//! `end_freshness_measurements` requests stop for all live workers, then joins each with no total time bound.
//! Discovery absence counts a tracked file as removed; a file lost between discovery and reading is skipped for
//! that count, unlike per-path reconciliation.

mod check_synthesis;
mod classify_path;
mod close_index_state;
mod definition_delta;
mod definition_pairs;
mod delta_opens_synthesis;
mod distinct_files;
mod finish_sync;
mod follow_detected_frameworks;
mod follow_sync_frameworks;
mod heal_zero_node_rows;
mod incoming_edge;
mod incoming_edges;
mod is_overlay_layer;
mod job_mark;
mod layer_batch_size;
mod module_config_stamp_step;
mod module_config_step;
mod never_parsed;
mod open_synthesis;
mod owned_index_state;
mod pair_reindexed_nodes;
mod plan_rebind;
mod prepare_replacement;
mod reattach_edges;
mod rebind_reopen;
mod rebind_step;
mod rebind_wanted;
mod reconcile;
mod reextract;
mod refresh_stats;
mod refresh_step;
mod remove_each;
mod remove_files;
mod remove_tracked;
mod replace_bundles;
mod replacement_report;
mod resurrect_stale_resolution_edges;
mod run_sync;
mod scope_digest;
mod scope_verdict;
mod scope_verdict_of;
mod summed_resolution;
mod sweep_step;
mod sync_framework_names;
mod sync_paths;
mod sync_paths_counted;
mod sync_plan;
mod sync_repo;
mod sync_repo_counted;
mod sync_result;
mod sync_run;
mod sync_run_cancelled;
mod sync_run_synthesis_marks;
mod sync_scope;
mod sync_synthesis_due;
mod synthesis_marks;
pub(crate) use classify_path::classify_path;
pub(crate) use close_index_state::close_index_state;
pub(crate) use definition_delta::definition_delta;
pub(crate) use definition_pairs::definition_pairs;
pub(crate) use delta_opens_synthesis::delta_opens_synthesis;
pub(crate) use heal_zero_node_rows::heal_zero_node_rows;
pub(crate) use layer_batch_size::layer_batch_size;
pub(crate) use rebind_step::{RETRY_PER_MODULE_CEILING, RETRY_PER_NAME_CEILING};
pub(crate) use resurrect_stale_resolution_edges::resurrect_stale_resolution_edges;
pub(crate) use scope_digest::scope_digest;
pub use scope_verdict::ScopeVerdict;
pub use sync_paths::sync_paths;
pub(crate) use sync_paths_counted::sync_paths_counted;
pub use sync_repo::sync_repo;
pub use sync_result::SyncResult;
#[cfg(test)]
mod check_synthesis_tests;
#[cfg(test)]
mod classify_path_tests;
#[cfg(test)]
mod close_index_state_tests;
#[cfg(test)]
mod definition_delta_tests;
#[cfg(test)]
mod definition_pairs_tests;
#[cfg(test)]
mod delta_opens_synthesis_tests;
#[cfg(test)]
mod distinct_files_tests;
#[cfg(any(test, feature = "test-support"))]
pub mod engine_test_support;
#[cfg(test)]
mod finish_sync_tests;
#[cfg(test)]
mod follow_detected_frameworks_tests;
#[cfg(test)]
mod follow_sync_frameworks_tests;
#[cfg(test)]
mod heal_zero_node_rows_tests;
#[cfg(test)]
mod incoming_edges_tests;
#[cfg(test)]
mod layer_batch_size_tests;
#[cfg(test)]
mod layered_test_reader;
#[cfg(test)]
mod layered_test_reader_tests;
#[cfg(test)]
mod module_config_stamp_step_tests;
#[cfg(test)]
mod module_config_step_tests;
#[cfg(test)]
mod never_parsed_tests;
#[cfg(test)]
mod open_synthesis_tests;
#[cfg(test)]
mod pair_reindexed_nodes_tests;
#[cfg(test)]
mod plan_rebind_tests;
#[cfg(test)]
mod prepare_replacement_tests;
#[cfg(test)]
mod reattach_edges_tests;
#[cfg(test)]
mod rebind_reopen_tests;
#[cfg(test)]
mod rebind_wanted_tests;
#[cfg(test)]
mod reconcile_tests;
#[cfg(test)]
mod reextract_tests;
#[cfg(test)]
mod refresh_stats_tests;
#[cfg(test)]
mod refresh_step_tests;
#[cfg(test)]
mod remove_each_tests;
#[cfg(test)]
mod remove_files_tests;
#[cfg(test)]
mod remove_tracked_tests;
#[cfg(test)]
mod replace_bundles_tests;
#[cfg(test)]
mod scope_digest_tests;
#[cfg(test)]
mod summed_resolution_tests;
#[cfg(test)]
mod sync_paths_tests;
#[cfg(test)]
mod sync_repo_tests;
#[cfg(test)]
mod sync_run_cancelled_tests;

#[cfg(test)]
mod sync_framework_names_tests;
