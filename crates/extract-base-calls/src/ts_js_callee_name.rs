//! The name a TS/JS call's callee writes when it is no member access (f2b04c92 tree-sitter.ts:681-705).

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use extract_base_receivers::{is_js_member_chain, peel_ts_js_receiver};

/// The name and where it starts, past the wrappers that keep it the same callee (`(fn)()`, `fn!()`, `(fn as F)()`,
/// a tagged template's type arguments), or None when the callee names nothing: a call, a function, a subscript,
/// `(0, fn)()`. A dotted chain in parentheses keeps its text, `(a.b)()` is `a.b`. The reference sits where the name
/// starts, where scope checks read it.
pub(crate) fn ts_js_callee_name<'tree>(func: Node<'tree>, source: &WalkSource<'_>) -> Option<(String, Node<'tree>)> {
    let mut cur = peel_ts_js_receiver(func);
    while cur.kind() == "instantiation_expression" {
        let inner = cur.child_by_field_name("function").or_else(|| cur.named_child(0))?;
        cur = peel_ts_js_receiver(inner);
    }
    match cur.kind() {
        "identifier" | "super" | "import" => Some((source.node_text(cur).to_string(), cur)),
        "member_expression" => {
            let chain: String = source.node_text(cur).split_whitespace().collect();
            is_js_member_chain(&chain, 1).then_some((chain, cur))
        }
        _ => None,
    }
}
