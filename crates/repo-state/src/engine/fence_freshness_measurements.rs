use std::path::Path;

use super::changes_since_index_report::ACTIVE_MEASUREMENTS;
use super::freshness_fence::FreshnessFence;

pub fn fence_freshness_measurements(database: &Path) -> FreshnessFence {
    ACTIVE_MEASUREMENTS.fence(database)
}
