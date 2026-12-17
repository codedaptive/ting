//! `incoming_edges`: a file's stored nodes and the edges other files point at them with.

use std::collections::{HashMap, HashSet};

use crate::incoming_edge::IncomingEdge;
use shared_model::Node;
use graph_api::EdgeReads;
use graph_api::NodeReads;
use graph_data::GraphError;

/// The nodes `store` holds for `path`, and every edge into them whose source is a node of another file, with that
/// node's file and language. Read before the file's rows are deleted: the delete removes these edges with the
/// nodes, and the sync either moves them to the node that replaces their target or turns them back into
/// references. Left out: an edge whose source node is not stored (there is nothing to resurrect it from), and an
/// edge whose source file is in `rewritten`, the files this sync removes or extracts again: their old nodes are
/// deleted in this sync, possibly in the same transaction as `path`'s, so a moved edge would point from a node that
/// is gone, and a resurrected reference would hang from one; a re-extracted file's own references bind it afresh.
pub(super) fn incoming_edges<S: NodeReads + EdgeReads + ?Sized>(
    store: &S,
    path: &str,
    rewritten: &HashSet<String>,
) -> Result<(Vec<Node>, Vec<IncomingEdge>), GraphError> {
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
            Some(IncomingEdge { edge, source_file, source_language })
        })
        .collect();
    Ok((prior, incoming))
}
