//! `inline_params`: an inlinable function's parameters, as SPEC rule 64 lists them.

use super::node_text::node_text;
use super::InlineParam;
use ::tree_sitter::Node;

/// Each parameter of `function`, in order: its text as written, and the name it binds (`self` included, `None`
/// for a Rust pattern). Comments, attributes and Python's bare `*` and `/` separators are not parameters.
pub(super) fn inline_params(function: Node, content: &str) -> Vec<InlineParam> {
    let Some(parameters) = function.child_by_field_name("parameters") else {
        return Vec::new();
    };
    let mut cursor = parameters.walk();
    let params = parameters
        .named_children(&mut cursor)
        .filter(|node| {
            !matches!(
                node.kind(),
                "line_comment" | "block_comment" | "comment" | "attribute_item" | "keyword_separator" | "positional_separator"
            )
        })
        .map(|node| InlineParam {
            name: param_name(node, content).map(str::to_owned),
            text: node_text(node, content).to_owned(),
        })
        .collect();
    params
}

/// The name a parameter (or a part of one) binds: an identifier's own text, `self`, or the name inside a Rust
/// `parameter` or `mut` pattern and a Python typed, default or splat parameter; `None` for any other pattern.
fn param_name<'c>(node: Node, content: &'c str) -> Option<&'c str> {
    match node.kind() {
        "identifier" => Some(node_text(node, content)),
        "self_parameter" | "self" => Some("self"),
        "parameter" => param_name(node.child_by_field_name("pattern")?, content),
        "default_parameter" | "typed_default_parameter" => param_name(node.child_by_field_name("name")?, content),
        "typed_parameter" | "list_splat_pattern" | "dictionary_splat_pattern" => param_name(node.named_child(0)?, content),
        "mut_pattern" => param_name(node.named_child(1)?, content),
        _ => None,
    }
}
