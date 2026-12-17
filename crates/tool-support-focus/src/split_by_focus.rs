//! Partition whole-repository graph results without changing their order.

use crate::in_focus;
use shared_model::Node;

/// The fork's `splitByFocus`: in-focus and outside nodes, stable within each side. With no focus all nodes
/// are inside. Traversal precedes this partition so an outside intermediate never hides an inside dependent.
pub fn split_by_focus(nodes: &[Node], prefixes: Option<&[String]>) -> (Vec<Node>, Vec<Node>) {
    nodes.iter().cloned().partition(|node| in_focus(&node.file_path, prefixes))
}
