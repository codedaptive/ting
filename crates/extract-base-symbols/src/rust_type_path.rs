//! Iterative reading of the grammar's impl/use path, preserving an absolute-path marker.

use ::tree_sitter::Node;
use extract_base_positions::WalkSource;

pub(super) fn rust_type_path(node: Option<Node>, source: &WalkSource<'_>) -> Vec<String> {
    let mut pending: Vec<Node> = node.into_iter().collect();
    let mut parts = Vec::new();
    while let Some(node) = pending.pop() {
        match node.kind() {
            "generic_type" | "reference_type" => pending.extend(node.child_by_field_name("type")),
            "scoped_type_identifier" | "scoped_identifier" => {
                if node.child_by_field_name("path").is_none() && source.node_text(node).starts_with("::") {
                    parts.push("::".into());
                }
                pending.extend(node.child_by_field_name("name"));
                pending.extend(node.child_by_field_name("path"));
            }
            "type_identifier" | "identifier" | "crate" | "self" | "super" => {
                parts.push(source.node_text(node).to_string());
            }
            _ => {}
        }
    }
    parts
}
