//! `GraphQueryManager::get_node_metrics`: a node's edge counts and depth.

use ::shared_model::EdgeKind;

use super::graph_query_manager::GraphQueryManager;
use super::node_metrics::NodeMetrics;

impl GraphQueryManager<'_> {
    /// The edge counts of `node_id` and the number of its containers. A missing node has all zeros.
    pub fn get_node_metrics(&self, node_id: &str) -> NodeMetrics {
        let incoming = self.reader.incoming_edges(node_id, &[]);
        let outgoing = self.reader.outgoing_edges(node_id, &[]);
        let count =
            |edges: &[::shared_model::Edge], kind| edges.iter().filter(|e| e.kind == kind).count();
        NodeMetrics {
            incoming_edge_count: incoming.len(),
            outgoing_edge_count: outgoing.len(),
            call_count: count(&outgoing, EdgeKind::Calls),
            caller_count: count(&incoming, EdgeKind::Calls),
            child_count: count(&outgoing, EdgeKind::Contains),
            depth: self.traverser.get_ancestors(node_id).len(),
        }
    }
}
