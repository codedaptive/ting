//! `HierarchyEntry`: one type in a hierarchy, and the edge that puts it there.

use ::shared_model::Edge;
use ::shared_model::Node;

use super::hierarchy_relation::HierarchyRelation;

/// One supertype or subtype of the focus.
#[derive(Debug, Clone, PartialEq)]
pub struct HierarchyEntry {
    /// The type.
    pub node: Node,
    /// Steps from the focus; 1 is declared directly on the focus (either way).
    pub depth: u32,
    /// The entry one step nearer the focus, the row this one hangs off; the focus's id at depth 1.
    pub parent_id: String,
    /// `implements` when the edge is one, else `extends`.
    pub relation: HierarchyRelation,
    /// The edge, oriented subtype to supertype as the code declares it.
    pub edge: Edge,
    /// The edge was synthesized rather than parsed (provenance `heuristic`): Go's implicit interface satisfaction,
    /// a framework registry.
    pub synthesized: bool,
    /// Direct subtypes of this entry that are not in the returned set.
    pub hidden_subtypes: usize,
}
