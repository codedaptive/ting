//! `NodeEdge`: a node reached and the edge that reached it.

use ::shared_model::Edge;
use ::shared_model::Node;

/// A caller, callee or usage: the node at the far end of `edge`.
#[derive(Debug, Clone, PartialEq)]
pub struct NodeEdge {
    /// The node reached.
    pub node: Node,
    /// The edge it was reached through.
    pub edge: Edge,
}

/// A node on a path and the edge that led to it; the first step has no edge.
#[derive(Debug, Clone, PartialEq)]
pub struct PathStep {
    /// The node at this step.
    pub node: Node,
    /// The edge from the previous step; `None` on the first.
    pub edge: Option<Edge>,
}
