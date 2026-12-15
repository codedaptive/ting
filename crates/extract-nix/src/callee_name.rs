//! nix.ts:10-22 `getCalleeName`: the function at the head of a curried apply chain.

use super::{js_trimmed, unwrap_variable_expression};
use ::extract_base::tree_sitter::WalkSource;
use ::tree_sitter::Node;

/// The trimmed text of the innermost function of `node`'s apply chain (`f a b` gives `f`) when it is an identifier
/// or a select expression (`pkgs.callPackage`); `None` for any other head, such as a parenthesized lambda.
pub(crate) fn callee_name(node: Node, source: &WalkSource<'_>) -> Option<String> {
    let mut current = node;
    while current.kind() == "apply_expression" {
        let Some(function) = current.child_by_field_name("function").or_else(|| current.named_child(0)) else {
            break;
        };
        current = function;
    }
    let current = unwrap_variable_expression(current);
    matches!(current.kind(), "identifier" | "select_expression").then(|| js_trimmed(source.node_text(current)).to_owned())
}
