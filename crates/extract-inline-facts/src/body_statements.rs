//! `body_statements`: the statements a function body is made of, as SPEC rule 64 counts them.

use ::tree_sitter::Node;

/// The statements of a function's `body`, in order, with a Rust tail expression as one: comments and Rust empty
/// statements (`;`) are not statements, and a Python docstring that opens the body is not counted.
pub(super) fn body_statements(body: Node) -> Vec<Node> {
    let mut cursor = body.walk();
    let mut statements: Vec<Node> = body
        .named_children(&mut cursor)
        .filter(|node| !matches!(node.kind(), "line_comment" | "block_comment" | "comment" | "empty_statement"))
        .collect();
    if statements.first().is_some_and(|first| is_docstring(*first)) {
        statements.remove(0);
    }
    statements
}

/// Whether `statement` is a Python expression statement made of a string alone.
fn is_docstring(statement: Node) -> bool {
    statement.kind() == "expression_statement"
        && statement.named_child_count() == 1
        && statement.named_child(0).is_some_and(|value| value.kind() == "string")
}
