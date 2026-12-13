//! Context deduplicates relationship triples, not source call-site coordinates.
use ::shared::Edge;
pub(super) fn append_context_edges(edges: &mut Vec<Edge>, incoming: &[Edge]) {
    for edge in incoming {
        if !edges.iter().any(|e| e.source == edge.source && e.target == edge.target && e.kind == edge.kind) {
            edges.push(edge.clone());
        }
    }
}
