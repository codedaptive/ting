//! `keep_stored_endpoints`: the edges whose two ends the store holds.

use std::collections::{BTreeSet, HashSet};

use ::shared_model::Edge;
use graph_api::NodeReads;
use graph_data::GraphError;

/// The edges of `edges` whose source and target are both stored nodes, in their order; `dropped` counts the rest
/// (the fork's `insertEdges`, which skips an edge with a missing end instead of failing its foreign key).
pub(crate) fn keep_stored_endpoints(
    store: &dyn NodeReads,
    edges: Vec<Edge>,
    dropped: &mut usize,
) -> Result<Vec<Edge>, GraphError> {
    let ends: BTreeSet<&str> = edges
        .iter()
        .flat_map(|e| [e.source.as_str(), e.target.as_str()])
        .collect();
    let ends: Vec<&str> = ends.into_iter().collect();
    let stored: HashSet<String> = store
        .nodes_by_ids(&ends)?
        .into_iter()
        .map(|n| n.id)
        .collect();
    let (kept, gone): (Vec<Edge>, Vec<Edge>) = edges
        .into_iter()
        .partition(|e| stored.contains(&e.source) && stored.contains(&e.target));
    *dropped += gone.len();
    Ok(kept)
}
