//! Relationship labels for CLI callers and callees.

use ::shared_model::Edge;
use ::shared_model::EdgeKind;

/// Deduplicates kinds at the listed end of each edge in first-seen order.
pub(super) fn relationships<'a>(command: &str, edges: &'a [Edge], id: &str) -> Vec<&'a EdgeKind> {
    let mut kinds = Vec::new();
    for edge in edges {
        let end = if command == "callers" {
            &edge.source
        } else {
            &edge.target
        };
        if end == id && !kinds.contains(&&edge.kind) {
            kinds.push(&edge.kind);
        }
    }
    kinds
}
