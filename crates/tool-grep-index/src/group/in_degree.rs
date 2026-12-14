use super::in_degree_counts::InDegreeCounts;
use ::shared::EdgeKind;
use ::shared::Node;
use graph_api::IndexRead;
use ::store::StoreError;
use ::tool_support::queries_shared::is_candidate_edge;
use std::collections::HashMap;

/// Port of grep-core.ts `IN_DEGREE_SQL`: count rows, not distinct callers.
pub fn in_degree(store: &dyn IndexRead, target: &Node) -> Result<InDegreeCounts, StoreError> {
    let edges = store.edges_in(
        &target.id,
        &[
            EdgeKind::Calls,
            EdgeKind::References,
            EdgeKind::Imports,
            EdgeKind::Implements,
            EdgeKind::Extends,
        ],
    )?;
    let sources: Vec<_> = edges.iter().map(|edge| edge.source.as_str()).collect();
    let files: HashMap<_, _> = store
        .nodes_by_ids(&sources)?
        .into_iter()
        .map(|node| (node.id, node.file_path))
        .collect();
    Ok(InDegreeCounts {
        all: edges.len(),
        questionable: edges
            .iter()
            .filter(|edge| {
                is_candidate_edge(
                    edge.kind,
                    edge.metadata.as_ref(),
                    files.get(&edge.source).map(String::as_str),
                    Some(&target.file_path),
                )
            })
            .count(),
    })
}
