//! A TypeScript callee without the `await` or prefix operator the grammar put on it (e338c283 tree-sitter.ts:678-695).

use ::tree_sitter::Node;

/// The typescript grammar parses `await f<T>(x)` as a call whose callee is `await f` (#2586), and a prefix operator
/// over a generic call the same way (`!settings.get<boolean>('X')`, `void apiRequest<T>()`). The call is to `f`.
/// Peels every `await` and prefix operator, skipping a comment written after an `await`.
pub fn peel_ts_prefixed_callee(node: Node) -> Node {
    let mut cur = node;
    loop {
        let inner = match cur.kind() {
            "unary_expression" => cur.child_by_field_name("argument"),
            "await_expression" => {
                let mut cursor = cur.walk();
                let found = cur.named_children(&mut cursor).find(|c| c.kind() != "comment");
                found
            }
            _ => return cur,
        };
        let Some(next) = inner else {
            return cur;
        };
        cur = next;
    }
}
