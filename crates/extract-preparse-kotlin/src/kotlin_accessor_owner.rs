//! The property an own-line accessor belongs to (kotlin.ts:128-141 at 4fdda779, kotlinAccessorOwner): the first
//! preceding named sibling that is not an accessor, when it is a `property_declaration`.

use ::tree_sitter::Node;

pub(super) fn kotlin_accessor_owner(node: Node) -> Option<Node> {
    let mut sibling = node.prev_named_sibling();
    while let Some(previous) = sibling {
        if !matches!(previous.kind(), "getter" | "setter") {
            return (previous.kind() == "property_declaration").then_some(previous);
        }
        sibling = previous.prev_named_sibling();
    }
    None
}
