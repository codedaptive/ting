//! `can_have_hierarchy`: whether a node's kind can sit in a type hierarchy.

use ::shared_model::Node;

use super::hierarchy_kinds::HIERARCHY_KINDS;

/// Whether `node` could have a hierarchy at all. Cheap enough to gate on before any read: a function never has
/// one, and most symbols a reader opens are functions.
pub fn can_have_hierarchy(node: &Node) -> bool {
    HIERARCHY_KINDS.contains(&node.kind)
}
