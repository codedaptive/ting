//! `may_pipeline`: whether the next batch's run, begun before this one is written, may stand.

use resolve_store_results::ChunkOut;
use ::shared_model::EdgeKind;

/// Whether the batch after the one that gave `out` may resolve on the pool before `out` is written, so a run of it
/// begun ahead is kept: only in the dependents phase (`dependents_phase`), and only when neither of `out`'s edge
/// lists holds an `extends` or `implements` edge, the kinds resolution reads back (index.ts:86
/// `RESOLUTION_READ_EDGE_KINDS`, 2974-2979, 3076-3079). Then the writes change nothing the workers read: the next
/// batch's rows lie above this one's, and no supertype answer moves. Otherwise the run begun ahead is discarded and
/// the next batch begun again after the writes.
pub(crate) fn may_pipeline(dependents_phase: bool, out: &ChunkOut) -> bool {
    dependents_phase
        && !out
            .edges
            .iter()
            .chain(&out.type_member_edges)
            .any(|e| matches!(e.kind, EdgeKind::Extends | EdgeKind::Implements))
}
