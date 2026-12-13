//! `NodeMetrics`: edge counts and nesting depth of one node.

/// What `get_node_metrics` returns.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NodeMetrics {
    /// Edges into the node, of every kind.
    pub incoming_edge_count: usize,
    /// Edges out of the node, of every kind.
    pub outgoing_edge_count: usize,
    /// Outgoing `calls` edges.
    pub call_count: usize,
    /// Incoming `calls` edges.
    pub caller_count: usize,
    /// Outgoing `contains` edges.
    pub child_count: usize,
    /// Number of containers above the node.
    pub depth: usize,
}
