mod bounded_measurement;
mod changes_since_index;
mod changes_since_index_options;
mod changes_since_index_options_default;
mod classify_discovered_path;
mod count_candidate_changes;
mod count_change_core;
mod count_changes_since_index;
mod count_layer_changes;
mod count_pending_changes;
mod count_plain_changes;
mod count_recorded_changes;
mod default_measurement_timeout;
mod end_freshness_measurements;
mod fence_freshness_measurements;
mod freshness_fence;
mod head_at_recorded;
mod index_settled;
mod indexed_dirty_paths;
mod indexed_dirty_paths_key;
mod is_scope_file;
mod layer_scope;
mod layer_scope_digest_key;
mod left_out_paths;
mod links_into;
mod load_timeout;
mod measurement_admission;
mod measurement_budget_left;
mod measurement_fence;
mod measurement_leave;
mod measurement_pending;
#[cfg(test)]
mod measurement_phase;
mod measurement_registry;
mod measurement_root;
mod measurement_settlement;
mod measurement_shutdown;
mod measurement_stop;
mod measurement_wait;
mod measurement_worker;
pub mod merge_candidates;
pub mod path_change;
mod pending_change_counts;
mod pending_change_counts_include;
mod plain_scope;
mod read_layer_scope;
mod read_plain_scope;
mod read_settled_scope;
mod root_prefix;
mod route_pending_counts;
mod scope_digest;
mod scope_digest_key;
mod scope_verdict;
mod scope_verdict_of;
mod set_default_measurement_timeout;
mod settle_registered;
mod settled_scope;
mod settled_scope_of;
mod stat_says_unchanged;
mod store_timeout;
pub mod sync_candidate;
mod vcs_changes;
mod vcs_changes_since;
pub mod whole_tree_candidates;
pub use changes_since_index::changes_since_index;
pub use changes_since_index_options::ChangesSinceIndexOptions;
pub use count_changes_since_index::count_changes_since_index;
pub(crate) use count_layer_changes::count_layer_changes;
pub use count_pending_changes::count_pending_changes;
use count_plain_changes::count_plain_changes;
use count_recorded_changes::count_recorded_changes;
pub use end_freshness_measurements::end_freshness_measurements;
pub use fence_freshness_measurements::fence_freshness_measurements;
pub use freshness_fence::FreshnessFence;
pub use index_settled::index_settled;
pub use indexed_dirty_paths::indexed_dirty_paths;
pub use indexed_dirty_paths_key::INDEXED_DIRTY_PATHS_KEY;
pub(crate) use is_scope_file::is_scope_file;
pub use layer_scope::LayerScope;
pub use layer_scope_digest_key::LAYER_SCOPE_DIGEST_KEY;
pub use left_out_paths::left_out_paths;
pub use links_into::links_into;
pub use pending_change_counts::PendingChangeCounts;
use plain_scope::PlainScope;
pub use read_layer_scope::read_layer_scope;
use read_plain_scope::read_plain_scope;
use read_settled_scope::read_settled_scope;
pub use root_prefix::root_prefix;
use route_pending_counts::route_pending_counts;
pub use scope_digest::scope_digest;
pub(crate) use scope_digest::scope_digest_reading;
pub use scope_digest_key::SCOPE_DIGEST_KEY;
pub use scope_verdict::ScopeVerdict;
pub use set_default_measurement_timeout::set_default_measurement_timeout;
use settled_scope::SettledScope;
use settled_scope_of::settled_scope_of;
pub use stat_says_unchanged::stat_says_unchanged;
pub use vcs_changes::VcsChanges;
pub use vcs_changes_since::vcs_changes_since;
#[cfg(any(test, feature = "test-support"))]
mod measurement_test_lock;
#[cfg(any(test, feature = "test-support"))]
pub use measurement_test_lock::probe as measurement_test_lock;
#[cfg(test)]
mod bounded_measurement_tests;
#[cfg(test)]
mod changes_since_index_options_default_tests;
#[cfg(test)]
mod changes_since_index_options_tests;
#[cfg(test)]
mod changes_since_index_tests;
#[cfg(test)]
mod classify_discovered_path_tests;
#[cfg(test)]
mod count_candidate_changes_tests;
#[cfg(test)]
mod count_change_core_tests;
#[cfg(test)]
mod count_changes_since_index_tests;
#[cfg(test)]
mod count_layer_changes_tests;
#[cfg(test)]
mod count_plain_changes_tests;
#[cfg(test)]
mod count_recorded_changes_tests;
#[cfg(test)]
mod default_measurement_timeout_tests;
#[cfg(test)]
mod end_freshness_measurements_tests;
#[cfg(test)]
mod fence_freshness_measurements_tests;
#[cfg(test)]
mod freshness_fence_tests;
#[cfg(test)]
mod head_at_recorded_tests;
#[cfg(test)]
mod indexed_dirty_paths_tests;
#[cfg(test)]
mod is_scope_file_tests;
#[cfg(test)]
mod left_out_paths_tests;
#[cfg(test)]
mod links_into_tests;
#[cfg(test)]
mod load_timeout_tests;
#[cfg(test)]
mod measurement_admission_tests;
#[cfg(test)]
mod measurement_budget_left_tests;
#[cfg(test)]
mod measurement_fence_tests;
#[cfg(test)]
mod measurement_leave_tests;
#[cfg(test)]
mod measurement_pending_tests;
#[cfg(test)]
mod measurement_phase_tests;
#[cfg(test)]
mod measurement_registry_tests;
#[cfg(test)]
mod measurement_root_tests;
#[cfg(test)]
mod measurement_settlement_tests;
#[cfg(test)]
mod measurement_shutdown_tests;
#[cfg(test)]
mod measurement_stop_tests;
#[cfg(test)]
mod measurement_test_lock_tests;
#[cfg(test)]
mod measurement_test_support;
#[cfg(test)]
mod measurement_test_support_tests;
#[cfg(test)]
mod measurement_wait_tests;
#[cfg(test)]
mod measurement_worker_tests;
#[cfg(test)]
mod merge_candidates_tests;
#[cfg(test)]
mod pending_change_counts_tests;
#[cfg(test)]
mod root_prefix_tests;
#[cfg(test)]
mod route_pending_counts_tests;
#[cfg(test)]
mod scope_digest_tests;
#[cfg(test)]
mod set_default_measurement_timeout_tests;
#[cfg(test)]
mod settle_registered_tests;
#[cfg(test)]
mod settled_scope_of_tests;
#[cfg(test)]
mod stat_says_unchanged_tests;
#[cfg(test)]
mod store_timeout_tests;
