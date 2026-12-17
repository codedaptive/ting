//! `GraphQueryManager::get_filtered_subgraph`: the nodes a filter keeps, with the edges among them.

use ::shared_model::Node;
use ::shared_model::NodeKind;
use graph_traversal::Subgraph;

use super::graph_query_manager::GraphQueryManager;

/// The kinds read, in this order (the fork's list).
const KINDS: [NodeKind; 13] = [
    NodeKind::File,
    NodeKind::Module,
    NodeKind::Class,
    NodeKind::Struct,
    NodeKind::Union,
    NodeKind::Interface,
    NodeKind::Trait,
    NodeKind::Function,
    NodeKind::Method,
    NodeKind::Variable,
    NodeKind::Constant,
    NodeKind::Enum,
    NodeKind::TypeAlias,
];

impl GraphQueryManager<'_> {
    /// Nodes of the fork's thirteen kinds that `filter` keeps, kind by kind, and when `include_edges` the outgoing
    /// edges between kept nodes, node by node in that order. No roots.
    pub fn get_filtered_subgraph(
        &self,
        filter: &dyn Fn(&Node) -> bool,
        include_edges: bool,
    ) -> Subgraph {
        let mut sub = Subgraph::default();
        for kind in KINDS {
            for node in self.reader.nodes_by_kind(kind) {
                if filter(&node) {
                    sub.insert(node);
                }
            }
        }
        if include_edges {
            let ids: Vec<String> = sub.nodes().iter().map(|n| n.id.clone()).collect();
            for id in ids {
                let kept: Vec<_> = self
                    .reader
                    .outgoing_edges(&id, &[])
                    .into_iter()
                    .filter(|e| sub.contains(&e.target))
                    .collect();
                sub.edges.extend(kept);
            }
        }
        sub
    }
}
