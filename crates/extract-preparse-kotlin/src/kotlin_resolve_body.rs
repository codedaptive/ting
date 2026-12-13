//! A declaration's body by type, as the grammar has no fields (kotlin.ts:439-461 at 4fdda779, resolveBody): a
//! misparsed `{`-led `ERROR` body is taken like a real one (the first child of either sort wins), so a parent with a
//! nested `fun interface` keeps its methods.

use super::interfaces::is_error_class_body;
use ::tree_sitter::Node;

pub(super) fn kotlin_resolve_body(node: Node) -> Option<Node> {
    node.named_children(&mut node.walk()).find(|child| {
        is_error_class_body(*child) || matches!(child.kind(), "function_body" | "class_body" | "enum_class_body")
    })
}
