//! `ResolvedRef`: a reference linked to its target node.

use super::{ResolvedBy, UnresolvedRef};
use ::shared_model::EdgeKind;

/// A resolved reference (the fork's `ResolvedRef`).
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedRef {
    /// The reference this resolves.
    pub original: UnresolvedRef,
    /// Id of the target node.
    pub target_node_id: String,
    /// Confidence, 0 to 1.
    pub confidence: f64,
    /// The strategy that resolved it.
    pub resolved_by: ResolvedBy,
    /// The edge kind when it is not the reference's own (the original kind goes to `metadata.refKind`).
    pub edge_kind: Option<EdgeKind>,
    /// Extra metadata the strategy wants on the edge.
    pub metadata: Option<serde_json::Map<String, serde_json::Value>>,
    /// Picked by a name-only strategy (the receiver's word, not its type). Not persisted.
    pub by_name: bool,
    /// The other targets of a reference that names several.
    pub also_targets: Vec<AlsoTarget>,
}

impl ResolvedRef {
    /// A resolution of `original` to `target_node_id`: no edge-kind override, metadata or extra targets.
    pub fn new(
        original: &UnresolvedRef,
        target_node_id: &str,
        confidence: f64,
        by: ResolvedBy,
    ) -> ResolvedRef {
        ResolvedRef {
            original: original.clone(),
            target_node_id: target_node_id.to_string(),
            confidence,
            resolved_by: by,
            edge_kind: None,
            metadata: None,
            by_name: false,
            also_targets: Vec::new(),
        }
    }
}

/// The other targets when one reference names several (a navigation whose destination is a conditional reaches every
/// arm). `create_edges` fans these out into an edge apiece.
#[derive(Debug, Clone, PartialEq)]
pub struct AlsoTarget {
    /// The target node id.
    pub target_node_id: String,
    /// This target's own edge metadata.
    pub metadata: Option<serde_json::Map<String, serde_json::Value>>,
}
