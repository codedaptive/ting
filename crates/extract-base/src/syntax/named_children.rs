//! A node's named children collected, for hooks and passes that index or filter them more than once.

use ::tree_sitter::Node;

/// Every named child of `node`, in order.
pub fn named_children(node: Node) -> Vec<Node> {
    node.named_children(&mut node.walk()).collect()
}

/// The first named child of `node` whose kind is `kind`.
pub fn named_child_of_kind<'tree>(node: Node<'tree>, kind: &str) -> Option<Node<'tree>> {
    node.named_children(&mut node.walk()).find(|c| c.kind() == kind)
}
