//! The sibling accessors after a property, in source order (kotlin.ts:143-151 at 4fdda779, kotlinFollowingAccessors).

use ::tree_sitter::Node;

pub(super) fn kotlin_following_accessors(node: Node) -> Vec<Node> {
    let mut out = Vec::new();
    let mut sibling = node.next_named_sibling();
    while let Some(next) = sibling.filter(|next| matches!(next.kind(), "getter" | "setter")) {
        out.push(next);
        sibling = next.next_named_sibling();
    }
    out
}
