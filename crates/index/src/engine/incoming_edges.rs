use std::collections::{HashMap, HashSet};

use super::incoming_edge::IncomingEdge;
use ::shared::Node;
use ::store::EdgeReads;
use ::store::NodeReads;
use ::store::StoreError;

pub(super) fn incoming_edges<S: NodeReads + EdgeReads + ?Sized>(
    store: &S,
    path: &str,
    rewritten: &HashSet<String>,
) -> Result<(Vec<Node>, Vec<IncomingEdge>), StoreError> {
    let prior = store.nodes_by_file(path)?;
    if prior.is_empty() {
        return Ok((prior, Vec::new()));
    }
    let own: HashSet<&str> = prior.iter().map(|n| n.id.as_str()).collect();
    let ids: Vec<&str> = prior.iter().map(|n| n.id.as_str()).collect();
    let foreign: Vec<_> = store
        .edges_into(&ids, &[])?
        .into_iter()
        .filter(|e| !own.contains(e.source.as_str()))
        .collect();
    if foreign.is_empty() {
        return Ok((prior, Vec::new()));
    }
    let mut seen = HashSet::new();
    let source_ids: Vec<&str> = foreign
        .iter()
        .map(|e| e.source.as_str())
        .filter(|id| seen.insert(*id))
        .collect();
    let sources: HashMap<String, Node> = store
        .nodes_by_ids(&source_ids)?
        .into_iter()
        .map(|n| (n.id.clone(), n))
        .collect();
    let incoming = foreign
        .into_iter()
        .filter_map(|edge| {
            let source = sources.get(&edge.source).filter(|s| !rewritten.contains(&s.file_path))?;
            let (source_file, source_language) = (source.file_path.clone(), source.language);
            Some(IncomingEdge { edge, source_file, source_language, below: false })
        })
        .collect();
    Ok((prior, incoming))
}
