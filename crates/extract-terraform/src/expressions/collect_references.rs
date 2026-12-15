//! Every Terraform address an expression subtree names, in the fork's breadth-first order.

use super::emit_ref_from_variable_expr;
use ::extract_base::tree_sitter::WalkSource;
use ::std::collections::VecDeque;
use ::tree_sitter::Node;

/// Each address with the `variable_expr` it was read from, which positions its reference. The scan goes on below
/// a `variable_expr` too, so function arguments and nested expressions are all reached.
pub fn collect_references<'tree>(expr: Node<'tree>, source: &WalkSource<'_>) -> Vec<(Node<'tree>, String)> {
    let mut found = Vec::new();
    let mut queue = VecDeque::from([expr]);
    while let Some(node) = queue.pop_front() {
        if node.kind() == "variable_expr" {
            found.extend(emit_ref_from_variable_expr(node, source).into_iter().map(|name| (node, name)));
        }
        let mut cursor = node.walk();
        queue.extend(node.named_children(&mut cursor));
    }
    found
}
