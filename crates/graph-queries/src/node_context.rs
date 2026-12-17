//! `NodeContext`: a node with what surrounds it in the graph.

use ::shared_model::Node;
use graph_traversal::NodeEdge;

/// What `get_context` returns (the fork's `Context`).
#[derive(Debug, Clone, PartialEq)]
pub struct NodeContext {
    /// The node asked about.
    pub focal: Node,
    /// Its containers, immediate parent first.
    pub ancestors: Vec<Node>,
    /// What it directly contains.
    pub children: Vec<Node>,
    /// Edges into it other than `contains`, with their sources.
    pub incoming_refs: Vec<NodeEdge>,
    /// Edges out of it other than `contains`, with their targets.
    pub outgoing_refs: Vec<NodeEdge>,
    /// Targets of its `type_of` then `returns` edges, each once.
    pub types: Vec<Node>,
    /// Targets of the `imports` edges of the file that contains it.
    pub imports: Vec<Node>,
}
