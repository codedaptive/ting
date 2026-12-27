//! Cooperative shutdown of every live status measurement, including abandoned workers.

use super::changes_since_index_report::ACTIVE_MEASUREMENTS;

/// Ask every live worker to stop before joining any, settle active callers as unknown, then wait for every true
/// thread exit. A current native store/filesystem call may finish first; this shutdown has no total time bound.
/// New probes answer unknown during shutdown and may start clean measurements after it returns.
pub fn end_freshness_measurements() {
    ACTIVE_MEASUREMENTS.end();
}
