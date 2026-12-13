//! A TS/JS receiver without the wrappers that keep it the same object (f2b04c92 tree-sitter.ts:636-679).

use ::tree_sitter::Node;

/// `(x).m()`, `x!.m()`, `(x as T).m()`, `(x satisfies T).m()`, `(<T>x).m()` and `(await x).m()` all call `m` on what
/// `x` holds. The typescript grammar parses `a && b!.c()` as `(a && b)!.c()`; the `!` belongs to the right operand, so
/// a non-null over a binary expression peels to that operand.
pub fn peel_ts_js_receiver(node: Node) -> Node {
    let mut cur = node;
    loop {
        let mut inner = match cur.kind() {
            "type_assertion" => cur.named_child(cur.named_child_count().saturating_sub(1)),
            "parenthesized_expression"
            | "non_null_expression"
            | "as_expression"
            | "satisfies_expression"
            | "await_expression" => cur.named_child(0),
            _ => return cur,
        };
        if cur.kind() == "non_null_expression" {
            while let Some(binary) = inner.filter(|n| n.kind() == "binary_expression") {
                inner = binary.child_by_field_name("right");
            }
        }
        let Some(next) = inner else {
            return cur;
        };
        cur = next;
    }
}
