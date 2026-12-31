use ::shared::{Edge, EdgeKind};
use std::collections::HashMap;

fn edge_sort_key(edge: &Edge) -> (&str, &str, Option<u32>, Option<u32>) {
    (edge.kind.as_str(), &edge.target, edge.line, edge.column)
}

pub(super) fn insert_supertype_edge(map: &mut HashMap<String, Vec<Edge>>, edge: &Edge) -> bool {
    if !matches!(edge.kind, EdgeKind::Extends | EdgeKind::Implements) {
        return false;
    }
    let list = map.entry(edge.source.clone()).or_default();
    let key = edge_sort_key(edge);
    let Err(index) = list.binary_search_by(|e| edge_sort_key(e).cmp(&key)) else {
        return false;
    };
    list.insert(index, edge.clone());
    true
}
