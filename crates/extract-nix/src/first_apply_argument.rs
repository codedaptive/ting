//! nix.ts:140-152 `getFirstApplyArgument`: the first argument of a curried apply chain.

use ::tree_sitter::Node;

/// The `argument` field (else the second named child) of the innermost apply in `node`'s chain: `f a b` gives `a`.
pub(crate) fn first_apply_argument(node: Node) -> Option<Node> {
    let mut inner = node;
    while let Some(function) = inner
        .child_by_field_name("function")
        .or_else(|| inner.named_child(0))
        .filter(|function| function.kind() == "apply_expression")
    {
        inner = function;
    }
    inner.child_by_field_name("argument").or_else(|| inner.named_child(1))
}
