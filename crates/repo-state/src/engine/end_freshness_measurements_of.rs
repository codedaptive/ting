use std::path::Path;

use super::changes_since_index::ACTIVE_MEASUREMENTS;

pub fn end_freshness_measurements_of(database: &Path) {
    ACTIVE_MEASUREMENTS.end_of(database);
}
