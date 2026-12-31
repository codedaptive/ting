use super::incoming_edge::IncomingEdge;
use ::shared::pair_reindexed_nodes;
use ::shared::resurrect_ref_from_dropped_edge;
use ::shared::Edge;
use ::shared::Node;
use ::shared::UnresolvedReference;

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
            if !found.below {
                edges.push(Edge { target: target.clone(), ..found.edge });
            }
        } else if let Some(reference) =
            resurrect_ref_from_dropped_edge(&found.edge, &found.source_file, found.source_language)
        {
            references.push(reference);
        }
    }
    (edges, references)
}
