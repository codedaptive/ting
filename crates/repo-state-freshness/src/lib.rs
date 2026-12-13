//! Count pending changes inline or under a shared deadline.

use repo_state_candidates::{path_change, whole_tree_candidates};
mod bounded_measurement;
mod changes_since_index;
mod changes_since_index_options;
mod classify_discovered_path;
mod count_change_core;
mod count_changes_since_index;
mod default_measurement_timeout;
mod end_freshness_measurements;
mod measurement_admission;
mod measurement_pending;
mod measurement_registry;
mod measurement_root;
mod measurement_settlement;
mod measurement_shutdown;
mod measurement_stop;
mod measurement_worker;
mod pending_change_counts;
pub use changes_since_index::changes_since_index;
pub use changes_since_index_options::ChangesSinceIndexOptions;
pub use count_changes_since_index::count_changes_since_index;
pub use default_measurement_timeout::set_default_measurement_timeout;
pub use end_freshness_measurements::end_freshness_measurements;
pub use pending_change_counts::PendingChangeCounts;
#[cfg(any(debug_assertions, feature = "test-support"))]
mod measurement_test_lock;
#[cfg(any(debug_assertions, feature = "test-support"))]
pub use measurement_test_lock::probe as measurement_test_lock;

// Integration tests link the library without cfg(test). Release builds opt in via test-support.
#[cfg(any(debug_assertions, feature = "test-support"))]
mod measurement_phase;
#[cfg(any(debug_assertions, feature = "test-support"))]
#[doc(hidden)]
pub mod measurement_test_support;
