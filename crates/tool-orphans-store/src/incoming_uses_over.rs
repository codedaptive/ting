//! `incoming_uses_over`: fork store.ts `incomingUses`, the edges into the targets joined to both end nodes.

use std::collections::{BTreeSet, HashMap};

use ::shared::{EdgeKind, Node};
use ::store::{EdgeReads, NodeReads, StoreError};

use super::as_strs::as_strs;
use tool_orphans_model::IncomingUse;

/// Edge kinds that are not a use: containment and export (fork `NOT_A_USE`).
const NOT_A_USE: [EdgeKind; 2] = [EdgeKind::Contains, EdgeKind::Exports];

/// Every edge into `target_ids` except `contains` and `exports`, with its source node's span, its target's file, and
/// the edge's recorded line and column as the index holds them.
/// An edge whose source or target node is not in the index is dropped, as the fork's inner joins drop it.
pub(super) fn incoming_uses_over<R: NodeReads + EdgeReads + ?Sized>(
    reads: &R,
    target_ids: &[String],
) -> Result<Vec<IncomingUse>, StoreError> {
    if target_ids.is_empty() {
        return Ok(Vec::new());
    }
    // An empty kind list reads every kind; the two non-uses are dropped here.
    let edges: Vec<_> = reads.edges_into(&as_strs(target_ids), &[])?.into_iter().filter(|e| !NOT_A_USE.contains(&e.kind)).collect();
    let ends: BTreeSet<&str> = edges.iter().flat_map(|e| [e.source.as_str(), e.target.as_str()]).collect();
    let nodes: HashMap<String, Node> = reads.nodes_by_ids(&ends.into_iter().collect::<Vec<_>>())?.into_iter().map(|n| (n.id.clone(), n)).collect();
    Ok(edges
        .into_iter()
        .filter_map(|e| {
            let (s, t) = (nodes.get(&e.source)?, nodes.get(&e.target)?);
            Some(IncomingUse {
                target_path: t.file_path.clone(),
                kind: e.kind.as_str().to_owned(),
                line: e.line.unwrap_or(s.start_line),
                recorded_line: e.line,
                column: e.column,
                metadata: e.metadata,
                source_name: s.name.clone(),
                source_path: s.file_path.clone(),
                source_start: s.start_line,
                source_end: s.end_line,
                source_start_column: s.start_column,
                source_end_column: s.end_column,
                source: e.source,
                target: e.target,
            })
        })
        .collect())
}
