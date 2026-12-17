//! `GraphQueryManager::get_context`: a node with its ancestors, children, references, types and imports.

use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;
use graph_traversal::NodeEdge;

use super::graph_query_manager::GraphQueryManager;
use super::node_context::NodeContext;

impl GraphQueryManager<'_> {
    /// The context of `node_id`; `Err("Node not found: <id>")` when there is no such node. References skip
    /// `contains` edges (those are the ancestors and children); `types` are the targets of `type_of` edges then
    /// `returns` edges, each once; `imports` are the targets of the `imports` edges of the nearest `file` ancestor.
    pub fn get_context(&self, node_id: &str) -> Result<NodeContext, String> {
        let focal = self
            .reader
            .node_by_id(node_id)
            .ok_or_else(|| format!("Node not found: {node_id}"))?;
        let ancestors = self.traverser.get_ancestors(node_id);
        let children = self.traverser.get_children(node_id);

        let refs = |edges: Vec<::shared_model::Edge>,
                    far: fn(&::shared_model::Edge) -> &str|
         -> Vec<NodeEdge> {
            edges
                .into_iter()
                .filter(|e| e.kind != EdgeKind::Contains)
                .filter_map(|edge| {
                    self.reader
                        .node_by_id(far(&edge))
                        .map(|node| NodeEdge { node, edge })
                })
                .collect()
        };
        let incoming_refs = refs(self.reader.incoming_edges(node_id, &[]), |e| &e.source);
        let outgoing_refs = refs(self.reader.outgoing_edges(node_id, &[]), |e| &e.target);

        let mut types: Vec<::shared_model::Node> = Vec::new();
        for kind in [EdgeKind::TypeOf, EdgeKind::Returns] {
            for edge in self.reader.outgoing_edges(node_id, &[kind]) {
                if let Some(t) = self.reader.node_by_id(&edge.target) {
                    if !types.iter().any(|seen| seen.id == t.id) {
                        types.push(t);
                    }
                }
            }
        }

        let imports = match ancestors.iter().find(|a| a.kind == NodeKind::File) {
            Some(file) => self
                .reader
                .outgoing_edges(&file.id, &[EdgeKind::Imports])
                .iter()
                .filter_map(|e| self.reader.node_by_id(&e.target))
                .collect(),
            None => Vec::new(),
        };

        Ok(NodeContext {
            focal,
            ancestors,
            children,
            incoming_refs,
            outgoing_refs,
            types,
            imports,
        })
    }
}
