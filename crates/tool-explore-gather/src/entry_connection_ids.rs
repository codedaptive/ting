//! Immediate context neighbors of entry symbols; type-only references do not turn shapes into implementations.
use crate::{is_type_kind, ExploreGather};
use shared_model::EdgeKind;
use std::collections::HashSet;
pub fn entry_connection_ids(gather: &ExploreGather) -> HashSet<String> {
    let entries = gather.subgraph.roots.iter().chain(&gather.named_ids).cloned().collect::<HashSet<_>>();
    let mut connected = HashSet::new();
    for edge in &gather.subgraph.edges {
        let types = edge.kind == EdgeKind::References
            && gather.subgraph.get(&edge.source).is_some_and(|n| is_type_kind(n.kind))
            && gather.subgraph.get(&edge.target).is_some_and(|n| is_type_kind(n.kind));
        if types {
            continue;
        }
        if entries.contains(&edge.source) {
            connected.insert(edge.target.clone());
        }
        if entries.contains(&edge.target) {
            connected.insert(edge.source.clone());
        }
    }
    connected
}
