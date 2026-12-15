//! `captures_applies`: SPEC rule 64's reason 3, `captures`.

use super::function_bindings::function_bindings;
use super::node_text::node_text;
use super::own_nodes::own_nodes;
use ::shared_model::Language;
use ::tree_sitter::Node;

/// Whether `function`'s own `body` holds a Python `nonlocal` or `global` (at any nesting, top level included), or
/// reads a name that a function enclosing it binds and it does not bind itself.
pub(super) fn captures_applies(function: Node, body: Node, content: &str, language: Language) -> bool {
    let nodes = own_nodes(body, language, true);
    if nodes.iter().any(|node| matches!(node.kind(), "nonlocal_statement" | "global_statement")) {
        return true;
    }
    let mut enclosing = Vec::new();
    let mut ancestor = function.parent();
    while let Some(node) = ancestor {
        if node.kind() == function.kind() {
            if let Some(outer_body) = node.child_by_field_name("body") {
                enclosing.extend(function_bindings(node, outer_body, content, language));
            }
        }
        ancestor = node.parent();
    }
    if enclosing.is_empty() {
        return false;
    }
    let own = function_bindings(function, body, content, language);
    nodes
        .into_iter()
        .filter(|node| node.kind() == "identifier" && is_read(*node))
        .map(|node| node_text(node, content))
        .any(|name| enclosing.contains(&name) && !own.contains(&name))
}

/// Whether an identifier stands for a value: not a segment of a Rust path, the attribute after a Python `.`, or
/// the name of a Python keyword argument.
fn is_read(identifier: Node) -> bool {
    identifier.parent().is_none_or(|parent| match parent.kind() {
        "scoped_identifier" => false,
        "attribute" => parent.child_by_field_name("attribute") != Some(identifier),
        "keyword_argument" => parent.child_by_field_name("name") != Some(identifier),
        _ => true,
    })
}
