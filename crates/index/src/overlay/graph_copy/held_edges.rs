use std::collections::BTreeMap;

use super::super::move_below::SourcedEdge;
use ::store::{Store, StoreError};

pub(super) fn held_edges(copy: &Store, held: &BTreeMap<String, Option<String>>) -> Result<Vec<SourcedEdge>, StoreError> {
    let mut edges = Vec::new();
    for path in held.keys() {
        let nodes = copy.nodes_by_file(path)?;
        let languages: BTreeMap<&str, _> = nodes.iter().map(|node| (node.id.as_str(), node.language)).collect();
        let ids: Vec<&str> = languages.keys().copied().collect();
        for edge in copy.edges_out_of(&ids, &[])? {
            if let Some(language) = languages.get(edge.source.as_str()).copied() {
                edges.push(SourcedEdge { edge, file: path.clone(), language });
            }
        }
    }
    Ok(edges)
}
