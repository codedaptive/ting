//! Explicit invalidation of every project's cached configuration.

use crate::lock_config_cache::lock_config_cache;

/// Forget all roots, including cached invalid configurations. The next load stats and, if possible, reads afresh.
pub fn clear_project_config_cache() {
    lock_config_cache().clear();
}
