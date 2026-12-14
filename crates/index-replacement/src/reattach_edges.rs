//! `reattach_edges`: move other files' edges onto the nodes that replace their targets.

use crate::incoming_edge::IncomingEdge;
use crate::pair_reindexed_nodes::pair_reindexed_nodes;
use ::resolve_base_resurrect::resurrect_ref_from_dropped_edge;
use shared_model::Edge;
use shared_model::Node;
use shared_model::UnresolvedReference;

/// The fork's `reattachCrossFileEdges`: for each of `incoming` (edges other files had into a file's `prior` nodes),
/// the same edge onto the node of `next` that replaces its target (`pair_reindexed_nodes`), or, when no node
/// replaces it (renamed, removed, or not told apart from a same-named sibling), the reference that created it,
/// resurrected for resolution to bind afresh. An edge with no reference stamp and no replacement is dropped:
/// rebuilding a reference from a plain name could bind where a full index never would.
pub(super) fn reattach_edges(
    incoming: Vec<IncomingEdge>,
    prior: &[Node],
    next: &[Node],
) -> (Vec<Edge>, Vec<UnresolvedReference>) {
    if incoming.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let replacement = pair_reindexed_nodes(prior, next);
    let (mut edges, mut references) = (Vec::new(), Vec::new());
    for found in incoming {
        if let Some(target) = replacement.get(&found.edge.target) {
            edges.push(Edge { target: target.clone(), ..found.edge });
        } else if let Some(reference) =
            resurrect_ref_from_dropped_edge(&found.edge, &found.source_file, found.source_language)
        {
            references.push(reference);
        }
    }
    (edges, references)
}
