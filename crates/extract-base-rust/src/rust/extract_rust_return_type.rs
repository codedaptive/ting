//! Declared return types normalized to names usable by chained-call resolution.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;
use std::sync::LazyLock;

pub(super) fn extract_rust_return_type(node: Node, source: &WalkSource<'_>) -> Option<String> {
    static GENERICS: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"<[^>]*>").unwrap_or_else(|error| panic!("{error}")));
    static NAME: LazyLock<regex::Regex> =
        LazyLock::new(|| regex::Regex::new(r"^[A-Za-z_][A-Za-z0-9_]*$").unwrap_or_else(|error| panic!("{error}")));
    let mut result = node.child_by_field_name("return_type")?;
    if result.kind() == "reference_type" {
        result = result
            .named_children(&mut result.walk())
            .find(|child| matches!(child.kind(), "type_identifier" | "scoped_type_identifier" | "generic_type"))
            .unwrap_or(result);
    }
    if matches!(result.kind(), "primitive_type" | "unit_type" | "tuple_type") {
        return None;
    }
    // Match the fork's non-nesting <[^>]*> removal, including its treatment of nested generics.
    let text = GENERICS.replace_all(source.node_text(result).trim(), "");
    let name = text.rsplit("::").next()?.trim();
    NAME.is_match(name)
        .then(|| if name == "Self" { "self" } else { name }.to_string())
}
