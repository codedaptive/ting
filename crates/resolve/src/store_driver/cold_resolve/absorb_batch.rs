use super::{ChunkOut, ColdTally};
use crate::store_driver::add_stats::add_stats;
use ::resolve_base::context::ColdContext;
use ::shared::{EdgeKind, ReferenceKind, UnresolvedReference};
use std::collections::HashSet;
pub(super) fn absorb_batch(
    ctx: &ColdContext,
    batch: &[UnresolvedReference],
    resolved: ChunkOut,
    update_supertypes: bool,
    tally: &mut ColdTally,
) {
    let out = &mut tally.resolution;
    let start = tally.resolved_edges.len();
    for edge in resolved.edges.into_iter().chain(resolved.type_member_edges) {
        if ctx.has_node(&edge.source) && ctx.has_node(&edge.target) {
            tally.resolved_edges.push(edge);
        } else {
            out.dropped_edges += 1;
        }
    }
    if update_supertypes {
        let resolved_supertype_refs: Vec<(&str, i64)> = resolved
            .resolved
            .iter()
            .filter_map(|r| {
                let orig = &r.original;
                if matches!(
                    orig.reference_kind,
                    ReferenceKind::Edge(EdgeKind::Extends | EdgeKind::Implements)
                ) {
                    orig.row_id.map(|id| (orig.from_node_id.as_str(), id))
                } else {
                    None
                }
            })
            .collect();
        ctx.record_supertype_batch(&tally.resolved_edges[start..], &resolved_supertype_refs);
    }

    out.deleted += resolved.resolved.len();
    let failed_ids: HashSet<i64> = resolved
        .unresolved
        .iter()
        .filter_map(|r| r.row_id)
        .collect();
    for r in batch {
        if r.row_id.is_some_and(|id| failed_ids.contains(&id)) {
            tally.failed_refs.push(r.clone());
            out.parked += 1;
        }
    }
    add_stats(&mut out.stats, &resolved.stats);
}
