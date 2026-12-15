//! `multi_return_applies`: SPEC rule 64's reason 4, `multi-return`.

use super::own_nodes::own_nodes;
use ::shared_model::Language;
use ::tree_sitter::Node;

/// The node kinds of a tuple value: Rust `(a, b)`, Python `(a, b)` and Python `a, b`.
const TUPLES: [&str; 3] = ["tuple_expression", "tuple", "expression_list"];

/// Whether the function returns from more than one place or returns several values. `statements` are its own
/// `body`'s (`body_statements`). More than one place: a `return` other than the first one that is itself a
/// statement of the body (so one inside a compound statement or an expression counts), or a Rust `?`, outside
/// nested closures, lambdas and functions. Several values: a returned tuple, or a Rust tail tuple.
pub(super) fn multi_return_applies(body: Node, statements: &[Node], language: Language) -> bool {
    let nodes = own_nodes(body, language, false);
    let leading = statements.iter().find_map(|statement| leading_return(*statement));
    let returns: Vec<Node> = nodes
        .iter()
        .copied()
        .filter(|node| matches!(node.kind(), "return_expression" | "return_statement"))
        .collect();
    nodes.iter().any(|node| node.kind() == "try_expression")
        || returns.iter().any(|node| Some(*node) != leading)
        || returns
            .iter()
            .filter_map(|node| node.named_child(0))
            .chain(statements.last().copied())
            .any(|value| TUPLES.contains(&value.kind()))
}

/// The `return` that `statement` is, directly or as a Rust expression statement.
fn leading_return(statement: Node) -> Option<Node> {
    let node = match statement.kind() {
        "expression_statement" => statement.named_child(0)?,
        _ => statement,
    };
    matches!(node.kind(), "return_expression" | "return_statement").then_some(node)
}
