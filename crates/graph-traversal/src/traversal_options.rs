//! `TraversalOptions`: the bounds and filters of a BFS or DFS traversal.

use ::shared_model::EdgeKind;
use ::shared_model::NodeKind;

/// The fork's `TraversalOptions`, every field given (its `Required<TraversalOptions>`).
#[derive(Debug, Clone, PartialEq)]
pub struct TraversalOptions {
    /// Levels walked from the start; `None` is the fork's `Infinity`.
    pub max_depth: Option<u32>,
    /// Edge kinds followed; empty follows every kind.
    pub edge_kinds: Vec<EdgeKind>,
    /// Kinds a reached node must have to be kept; empty keeps every kind.
    pub node_kinds: Vec<NodeKind>,
    /// Which way edges are followed.
    pub direction: TraversalDirection,
    /// Most nodes in the result.
    pub limit: usize,
    /// Whether the start node is in the result.
    pub include_start: bool,
}

impl Default for TraversalOptions {
    /// The fork's DEFAULT_OPTIONS: no depth bound, every kind, outgoing, 1000 nodes, the start included.
    fn default() -> TraversalOptions {
        TraversalOptions {
            max_depth: None,
            edge_kinds: Vec::new(),
            node_kinds: Vec::new(),
            direction: TraversalDirection::Outgoing,
            limit: 1000,
            include_start: true,
        }
    }
}

/// Which edges a traversal follows from each node: out of it, into it, or both (outgoing first).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TraversalDirection {
    /// Edges whose source is the node.
    #[default]
    Outgoing,
    /// Edges whose target is the node.
    Incoming,
    /// Both, outgoing edges before incoming ones.
    Both,
}
