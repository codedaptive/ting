//! Source-written conditions, whitespace-collapsed, unwrapped and capped at the fork's 80 UTF-16 units.
use crate::branch_written_condition;
use tree_sitter::Node;
pub(crate) fn branch_condition_text(node: Option<Node<'_>>, source: &str) -> String {
    let Some(mut node) = node else {
        return String::new();
    };
    while node.kind() == "parenthesized_expression" && node.named_child_count() == 1 {
        let Some(inner) = node.named_child(0) else {
            break;
        };
        node = inner;
    }
    branch_written_condition(&source[node.byte_range()])
}
