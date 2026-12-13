//! `edges_to`: the confidence and strategy of the stored edges from one file to one target.

use crate::support::store_index::StoreIndex;

/// The (confidence, resolvedBy) of every edge in `index` from a node of `from` to `target`.
pub fn edges_to(index: &StoreIndex, from: &str, target: &str) -> Vec<(f64, String)> {
    let node = |id: &str| index.nodes.iter().find(|n| n.id == id);
    let mut seen: Vec<(f64, String)> = index
        .edges
        .iter()
        .filter(|e| node(&e.source).is_some_and(|n| n.file_path == from))
        .filter(|e| {
            node(&e.target).is_some_and(|n| {
                n.qualified_name == target || (n.kind == ::shared_model::NodeKind::File && n.file_path == target)
            })
        })
        .filter_map(|e| {
            let metadata = e.metadata.as_ref()?;
            Some((
                metadata.get("confidence").and_then(|v| v.as_f64())?,
                metadata.get("resolvedBy").and_then(|v| v.as_str())?.to_owned(),
            ))
        })
        .collect();
    seen.sort_by(|a, b| a.partial_cmp(b).expect("no NaN confidence"));
    seen.dedup();
    seen
}
