//! `own_nodes`: the named nodes of a function body that belong to that function, not to one nested in it.

use ::shared_model::Language;
use ::tree_sitter::Node;

/// Every named node below `body`, without entering a nested function (Rust `function_item`, Python
/// `function_definition`); with `closures` false it does not enter a Rust closure or Python lambda either.
pub(super) fn own_nodes(body: Node, language: Language, closures: bool) -> Vec<Node> {
    let skip: &[&str] = match (language, closures) {
        (Language::Rust, true) => &["function_item"],
        (Language::Rust, false) => &["function_item", "closure_expression"],
        (_, true) => &["function_definition"],
        (_, false) => &["function_definition", "lambda"],
    };
    let mut nodes = Vec::new();
    let mut stack = vec![body];
    while let Some(node) = stack.pop() {
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if !skip.contains(&child.kind()) {
                nodes.push(child);
                stack.push(child);
            }
        }
    }
    nodes
}
