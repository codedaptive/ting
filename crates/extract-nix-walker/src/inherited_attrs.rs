//! nix.ts:123-125 `inheritedAttrs`: the attribute list of an `inherit` or `inherit (from)` statement.

use ::tree_sitter::Node;

/// `node`'s first named child of kind `inherited_attrs`.
pub(crate) fn inherited_attrs(node: Node) -> Option<Node> {
    let mut cursor = node.walk();
    let found = node.named_children(&mut cursor).find(|child| child.kind() == "inherited_attrs");
    found
}
