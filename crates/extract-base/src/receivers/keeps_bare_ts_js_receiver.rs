//! TS/JS receivers that still collapse to the bare method name (f2b04c92 tree-sitter.ts:739-759).

use crate::receivers::peel_ts_js_receiver;
use ::tree_sitter::Node;
use crate::positions::WalkSource;

/// `this` / `super` (the resolver reads the owner off the enclosing class) and a member chain rooted at either or at
/// `window` (the project-global escape). A subscript anywhere in the chain does not collapse: the bare name would
/// exact-match any project method of that name.
pub(crate) fn keeps_bare_ts_js_receiver(node: Node, source: &WalkSource<'_>) -> bool {
    let mut cur = node;
    while matches!(cur.kind(), "member_expression" | "subscript_expression") {
        if cur.kind() == "subscript_expression" {
            return false;
        }
        let Some(object) = cur.child_by_field_name("object") else {
            return false;
        };
        cur = peel_ts_js_receiver(object);
    }
    match cur.kind() {
        "this" | "super" => true,
        "identifier" => source.node_text(cur) == "window",
        _ => false,
    }
}
