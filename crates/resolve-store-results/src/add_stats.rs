//! `add_stats`: one batch's counts added to a run's.

use ::resolve_base_model::types::ResolutionStats;

/// Adds `batch` to `total`: the totals, and `by_method` key by key (the fork's aggregate in
/// `resolveAndPersistBatched`).
pub fn add_stats(total: &mut ResolutionStats, batch: &ResolutionStats) {
    total.total += batch.total;
    total.resolved += batch.resolved;
    total.unresolved += batch.unresolved;
    for (method, count) in &batch.by_method {
        *total.by_method.entry(method.clone()).or_insert(0) += count;
    }
}
