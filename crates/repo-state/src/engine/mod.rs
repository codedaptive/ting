//! Change counts, freshness measurements and sync candidates.

mod bounded_measurement;
mod changes_since_index;
mod changes_since_index_options;
mod changes_since_index_options_default;
mod classify_discovered_path;
mod count_change_core;
mod count_changes_since_index;
mod default_measurement_timeout;
mod end_freshness_measurements;
mod left_out_paths;
mod load_timeout;
mod measurement_admission;
mod measurement_pending;
#[cfg(test)]
mod measurement_phase;
mod measurement_registry;
mod measurement_root;
mod measurement_settlement;
mod measurement_shutdown;
mod measurement_stop;
mod measurement_worker;
pub mod merge_candidates;
pub mod path_change;
mod pending_change_counts;
mod set_default_measurement_timeout;
mod stat_says_unchanged;
mod store_timeout;
pub mod sync_candidate;
pub mod whole_tree_candidates;
pub use changes_since_index::changes_since_index;
pub use changes_since_index_options::ChangesSinceIndexOptions;
pub use count_changes_since_index::count_changes_since_index;
pub use end_freshness_measurements::end_freshness_measurements;
pub use left_out_paths::left_out_paths;
pub use pending_change_counts::PendingChangeCounts;
pub use set_default_measurement_timeout::set_default_measurement_timeout;
pub use stat_says_unchanged::stat_says_unchanged;
#[cfg(any(test, feature = "test-support"))]
mod measurement_test_lock;
#[cfg(any(test, feature = "test-support"))]
pub use measurement_test_lock::probe as measurement_test_lock;
#[cfg(test)]
mod measurement_test_support;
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
mod count_change_core_tests;
#[cfg(test)]
mod count_changes_since_index_tests;
#[cfg(test)]
mod default_measurement_timeout_tests;
#[cfg(test)]
mod end_freshness_measurements_tests;
#[cfg(test)]
mod left_out_paths_tests;
#[cfg(test)]
mod load_timeout_tests;
#[cfg(test)]
mod measurement_admission_tests;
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
mod measurement_test_support_tests;
#[cfg(test)]
mod measurement_worker_tests;
#[cfg(test)]
mod merge_candidates_tests;
#[cfg(test)]
mod pending_change_counts_tests;
#[cfg(test)]
mod set_default_measurement_timeout_tests;
#[cfg(test)]
mod stat_says_unchanged_tests;
#[cfg(test)]
mod store_timeout_tests;
