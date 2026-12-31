use std::collections::HashMap;

use super::super::move_below::SourcedEdge;
use ::shared::Edge;
use ::store::{NodeReads, StoreError};

pub(super) fn sourced_edges<R: NodeReads + ?Sized>(reader: &R, edges: Vec<Edge>) -> Result<Vec<SourcedEdge>, StoreError> {
    let ids: Vec<&str> = edges.iter().map(|edge| edge.source.as_str()).collect();
    let sources: HashMap<String, _> = reader
        .nodes_by_ids(&ids)?
        .into_iter()
        .map(|node| (node.id.clone(), (node.file_path, node.language)))
        .collect();
    Ok(edges
        .into_iter()
        .filter_map(|edge| {
            let (file, language) = sources.get(&edge.source)?.clone();
            Some(SourcedEdge { edge, file, language })
        })
        .collect())
}
