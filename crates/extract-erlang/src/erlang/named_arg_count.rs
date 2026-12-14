//! The grammar includes comments among named children; they are not arguments or MFA list elements.

use ::tree_sitter::Node;

pub(crate) fn named_arg_count(node: Option<Node>) -> usize {
    node.map_or(0, |node| {
        let mut cursor = node.walk();
        node.named_children(&mut cursor).filter(|n| n.kind() != "comment").count()
    })
}
