//! `statement_text`: the inlinable body text of a function's one statement (SPEC rule 64).

use super::node_text::node_text;
use ::tree_sitter::Node;

/// The text of `statement` as written, without a leading `return` and without a trailing `;`, when it is an
/// expression: the returned expression, the expression of an expression statement, or a Rust expression itself.
/// `None` when it is not an expression (rule 64, reason 6): a bare `return`; a Python assignment, any other simple
/// statement, or a compound statement; a Rust `let` or an item declared in the body.
pub(super) fn statement_text(statement: Node, content: &str) -> Option<String> {
    let value = match statement.kind() {
        "return_expression" | "return_statement" => statement.named_child(0)?,
        "expression_statement" if statement.named_child_count() == 1 => {
            return statement.named_child(0).and_then(|inner| statement_text(inner, content));
        }
        "expression_statement" => statement,
        kind if is_python_statement(kind) || is_rust_declaration(kind) => return None,
        _ => statement,
    };
    Some(node_text(value, content).trim_end_matches(';').trim_end().to_owned())
}

/// Whether `kind` is a Python statement or assignment, which is not an expression. A Python expression statement
/// holds expressions, assignments or `yield`; a statement node of any other kind is not an expression.
fn is_python_statement(kind: &str) -> bool {
    matches!(kind, "assignment" | "augmented_assignment")
        || (kind.ends_with("_statement") && kind != "expression_statement")
        || matches!(kind, "class_definition" | "decorated_definition" | "function_definition")
}

/// Whether `kind` is a Rust declaration statement other than a macro invocation: a `let`, or an item.
fn is_rust_declaration(kind: &str) -> bool {
    kind.ends_with("_item")
        || matches!(
            kind,
            "let_declaration" | "use_declaration" | "extern_crate_declaration" | "macro_definition" | "associated_type"
        )
}
