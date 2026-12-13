//! nix.ts:5-8 `unwrapVariableExpression`: a variable reference read as the identifier it names.

use ::tree_sitter::Node;

/// The first named child of a `variable_expression` (its identifier); any other node, or an empty one, as is.
pub(crate) fn unwrap_variable_expression(node: Node) -> Node {
    if node.kind() != "variable_expression" {
        return node;
    }
    node.named_child(0).unwrap_or(node)
}
