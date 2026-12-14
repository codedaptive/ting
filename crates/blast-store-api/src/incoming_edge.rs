//! `IncomingEdge`: one incoming edge, as the blast walk consumes it.

/// One incoming edge, as the walk consumes it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncomingEdge {
    /// The id of the node the edge comes from.
    pub source: String,
    /// The id of the node the edge points at.
    pub target: String,
    /// The edge's kind.
    pub kind: String,
    /// True for a `calls` edge the resolver bound by name only (`tool_support::queries_shared::is_candidate_edge`).
    pub questionable: bool,
}
