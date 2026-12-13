//! `GraphTraverser::get_call_graph`: a node with its callers and callees.

use super::graph_traverser::GraphTraverser;
use super::subgraph::Subgraph;

impl GraphTraverser<'_> {
    /// The focus, then its callers, then its callees, each to `depth` hops (the fork's default is 2), with the
    /// edges they were found by. Empty when the node does not exist.
    pub fn get_call_graph(&self, node_id: &str, depth: u32) -> Subgraph {
        let Some(focal) = self.reader.node_by_id(node_id) else {
            return Subgraph::default();
        };
        let mut sub = Subgraph {
            roots: vec![node_id.to_string()],
            ..Subgraph::default()
        };
        sub.insert(focal);
        for found in self
            .get_callers(node_id, depth)
            .into_iter()
            .chain(self.get_callees(node_id, depth))
        {
            sub.insert(found.node);
            sub.edges.push(found.edge);
        }
        sub
    }
}
