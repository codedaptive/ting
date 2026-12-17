//! `GraphTraverser::get_call_sites`: the fork's `getCallSites` (src/graph/traversal.ts, 4fdda779).

use std::collections::{HashMap, HashSet};

use ::shared_model::Edge;
use ::shared_model::EdgeKind;

use super::call_site_row::CallSiteDirection;
use super::call_site_row::CallSiteRow;
use super::caller_edge_kinds::CALLER_EDGE_KINDS;
use super::graph_traverser::GraphTraverser;

impl GraphTraverser<'_> {
    /// Direct callers or callees, one row per neighbour with all its distinct sites in reader order.
    /// Unlike the depth walks, includes the symbol's self-call as a recursive row so its sites can be
    /// surfaced for editing (fork #2909). Non-recursive rows keep the depth-one walk's order.
    pub fn get_call_sites(&self, node_id: &str, direction: CallSiteDirection) -> Vec<CallSiteRow> {
        let edges = match direction {
            CallSiteDirection::Callers => self.reader.incoming_edges(node_id, &CALLER_EDGE_KINDS),
            CallSiteDirection::Callees => self.reader.outgoing_edges(node_id, &CALLER_EDGE_KINDS),
        };
        if edges.is_empty() {
            return Vec::new();
        }
        let neighbour = |edge: &Edge| match direction {
            CallSiteDirection::Callers => edge.source.clone(),
            CallSiteDirection::Callees => edge.target.clone(),
        };
        let nodes = self.reader.nodes_by_ids(&edges.iter().map(neighbour).collect::<Vec<_>>());
        let mut rows: Vec<CallSiteRow> = Vec::new();
        let mut row_indices = HashMap::new();
        let mut sites = HashSet::new();
        for edge in edges {
            let Some(node) = nodes.get(&neighbour(&edge)) else {
                continue;
            };
            if !sites.insert(edge_site(&edge)) {
                continue;
            }
            let index = match row_indices.get(&node.id) {
                Some(&index) => index,
                None => {
                    let index = rows.len();
                    row_indices.insert(node.id.clone(), index);
                    rows.push(CallSiteRow {
                        node: node.clone(),
                        edges: Vec::new(),
                        recursive: node.id == node_id,
                    });
                    index
                }
            };
            rows[index].edges.push(edge);
        }
        rows
    }
}

/// The fork's `edgeSite`: metadata and provenance do not distinguish sites, only endpoints, kind and position.
fn edge_site(edge: &Edge) -> (String, String, EdgeKind, Option<u32>, Option<u32>) {
    (edge.source.clone(), edge.target.clone(), edge.kind, edge.line, edge.column)
}
