//! `candidate_rows`: the name-only call edges with their callers and targets (fork `CANDIDATE_SQL` in
//! `findSuspectsInDb`).

use super::CandidateRow;
use serde_json::Value;
use shared_model::{Edge, EdgeKind, Node};
use std::collections::{BTreeSet, HashMap};
use graph_api::{EdgeReads, NodeReads};
use graph_data::GraphError;
use tool_support_edges::{edge_confidence, is_candidate_edge};

/// The candidate rows in the store's `edges.id` order (the fork's query sets no order). An edge whose caller or
/// target node is missing is dropped, as the fork's inner joins drop it.
/// The fork streams its rows; this reads every calls edge into memory once.
/// Edges are first tested without their files (a superset of the final test), so only plausible endpoints are read.
pub fn candidate_rows<R: NodeReads + EdgeReads + ?Sized>(reads: &R) -> Result<Vec<CandidateRow>, GraphError> {
    let edges: Vec<Edge> = reads
        .edges_of_kind(&[EdgeKind::Calls])?
        .into_iter()
        .filter(|edge| is_candidate_edge(edge.kind, edge.metadata.as_ref(), None, None))
        .collect();
    let ids: BTreeSet<&str> = edges.iter().flat_map(|edge| [edge.source.as_str(), edge.target.as_str()]).collect();
    let nodes: HashMap<String, Node> = reads
        .nodes_by_ids(&ids.into_iter().collect::<Vec<_>>())?
        .into_iter()
        .map(|node| (node.id.clone(), node))
        .collect();
    Ok(edges
        .iter()
        .filter_map(|edge| {
            let source = nodes.get(&edge.source)?;
            let target = nodes.get(&edge.target)?;
            is_candidate_edge(edge.kind, edge.metadata.as_ref(), Some(&source.file_path), Some(&target.file_path))
                .then(|| row(edge, source, target))
        })
        .collect())
}

fn row(edge: &Edge, source: &Node, target: &Node) -> CandidateRow {
    let metadata = edge.metadata.as_ref();
    CandidateRow {
        caller_id: source.id.clone(),
        caller_name: source.name.clone(),
        caller_file: source.file_path.clone(),
        caller_language: source.language.as_str().into(),
        line: edge.line,
        ref_name: ref_name(metadata.and_then(|m| m.get("refName"))),
        resolved_by: metadata.and_then(|m| m.get("resolvedBy")).and_then(Value::as_str).unwrap_or_default().into(),
        confidence: edge_confidence(metadata.and_then(|m| m.get("confidence"))),
        target_id: target.id.clone(),
        target_name: target.name.clone(),
        target_qualified_name: target.qualified_name.clone(),
        target_kind: target.kind.as_str().into(),
        target_file: target.file_path.clone(),
        target_line: target.start_line,
        target_language: target.language.as_str().into(),
    }
}

/// `json_extract(metadata, '$.refName')` as the row carries it: a string as itself, null or absent as none, any
/// other JSON as its compact text (a boolean is `true` or `false`, where the fork's `json_extract` gives 1 or 0).
fn ref_name(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::Null => None,
        Value::String(text) => Some(text.clone()),
        other => Some(other.to_string()),
    }
}
