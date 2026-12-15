//! `defer_applies`: SPEC rule 64's reason 1, `defer`.

use super::last_segment::last_segment;
use super::own_nodes::own_nodes;
use ::shared_model::Language;
use ::tree_sitter::Node;

/// Whether `function` is `async`, or, when it has a `body`, its own body defers work: in Rust a `let` (`if let` and
/// `while let` included) at any depth, closures included, or a macro whose last path segment is `defer`; in Python a
/// `yield` outside a nested `def` or `lambda`, a `try` with `finally`, or a `with` or `async with`.
pub(super) fn defer_applies(function: Node, body: Option<Node>, content: &str, language: Language) -> bool {
    is_async(function)
        || body.is_some_and(|body| {
            own_nodes(body, language, language == Language::Rust).into_iter().any(|node| match node.kind() {
                "let_declaration" | "let_condition" | "yield" | "with_statement" => true,
                "try_statement" => children(node).any(|child| child.kind() == "finally_clause"),
                "macro_invocation" => node
                    .child_by_field_name("macro")
                    .and_then(|name| last_segment(name, content))
                    == Some("defer"),
                _ => false,
            })
        })
}

/// Whether `node` (a function, or a Rust `function_modifiers`) carries the `async` keyword.
fn is_async(node: Node) -> bool {
    children(node).any(|child| child.kind() == "async" || (child.kind() == "function_modifiers" && is_async(child)))
}

/// The direct children of `node`, named and anonymous.
fn children(node: Node) -> impl Iterator<Item = Node> {
    (0..node.child_count()).filter_map(move |index| node.child(index))
}
