//! A node's named children collected, for hooks and passes that index or filter them more than once.

use ::tree_sitter::Node;

/// Every named child of `node`, in order.
pub fn named_children(node: Node) -> Vec<Node> {
    node.named_children(&mut node.walk()).collect()
}
