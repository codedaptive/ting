//! `GraphTraverser::find_usages`: everything with an edge into a node.

use super::graph_traverser::GraphTraverser;
use super::node_edge::NodeEdge;

impl GraphTraverser<'_> {
    /// Every incoming edge of `node_id`, of any kind (`contains` included), with its source node, in edge order.
    pub fn find_usages(&self, node_id: &str) -> Vec<NodeEdge> {
        let incoming = self.reader.incoming_edges(node_id, &[]);
        if incoming.is_empty() {
            return Vec::new();
        }
        let ids: Vec<String> = incoming.iter().map(|e| e.source.clone()).collect();
        let sources = self.reader.nodes_by_ids(&ids);
        incoming
            .into_iter()
            .filter_map(|edge| {
                sources.get(&edge.source).map(|node| NodeEdge {
                    node: node.clone(),
                    edge,
                })
            })
            .collect()
    }
}
