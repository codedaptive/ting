//! `GraphTraverser::get_children`: the nodes a node directly contains.

use ::shared_model::EdgeKind;
use ::shared_model::Node;
use std::collections::HashSet;

use super::graph_traverser::GraphTraverser;

impl GraphTraverser<'_> {
    /// The targets of the `contains` edges of `node_id`, in edge order.
    pub fn get_children(&self, node_id: &str) -> Vec<Node> {
        let contains = self.reader.outgoing_edges(node_id, &[EdgeKind::Contains]);
        if contains.is_empty() {
            return Vec::new();
        }
        let ids: Vec<String> = contains.iter().map(|e| e.target.clone()).collect();
        let children = self.reader.nodes_by_ids(&ids);
        contains.iter().filter_map(|e| children.get(&e.target).cloned()).collect()
    }

    /// The containers of `node_id`, its immediate parent first, up to the root. A node has at most one container
    /// as a rule; where it has several, the first `contains` edge in edge order is followed. A cycle ends the walk.
    pub fn get_ancestors(&self, node_id: &str) -> Vec<Node> {
        let mut ancestors = Vec::new();
        let mut visited = HashSet::new();
        let mut current = node_id.to_string();
        while visited.insert(current.clone()) {
            let containing = self.reader.incoming_edges(&current, &[EdgeKind::Contains]);
            let Some(first) = containing.first() else {
                break;
            };
            let Some(parent) = self.reader.node_by_id(&first.source) else {
                break;
            };
            current = parent.id.clone();
            ancestors.push(parent);
        }
        ancestors
    }
}
