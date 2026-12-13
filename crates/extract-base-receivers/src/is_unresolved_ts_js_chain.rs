//! Identifier-rooted TS/JS member chains, which have no inferred property type (f2b04c92 tree-sitter.ts:617-629).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

/// Whether `node`'s member/subscript chain is rooted at an identifier other than `window` (#1566, #1707). Call-result
/// and `this` receivers have their own paths and are outside this guard.
pub(crate) fn is_unresolved_ts_js_chain(node: Node, source: &WalkSource<'_>) -> bool {
    let mut cur = Some(node);
    while let Some(link) = cur.filter(|n| matches!(n.kind(), "member_expression" | "subscript_expression")) {
        cur = link.child_by_field_name("object");
    }
    cur.is_some_and(|root| root.kind() == "identifier" && source.node_text(root) != "window")
}
