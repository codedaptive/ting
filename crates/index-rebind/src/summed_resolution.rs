//! `summed_resolution`: a sync's two resolution passes reported as one.

use ::resolve_store_results::StoreResolution;

/// `first` and `second` added together field by field, `by_method` per key, with `second`'s `counts`: the index's
/// sizes after the later pass.
pub(super) fn summed_resolution(first: &StoreResolution, second: StoreResolution) -> StoreResolution {
    let mut stats = second.stats;
    resolve_store_results::add_stats(&mut stats, &first.stats);
    StoreResolution {
        stats,
        edges: first.edges + second.edges,
        duplicate_edges: first.duplicate_edges + second.duplicate_edges,
        dropped_edges: first.dropped_edges + second.dropped_edges,
        deleted: first.deleted + second.deleted,
        parked: first.parked + second.parked,
        counts: second.counts,
    }
}
