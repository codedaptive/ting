//! Definition headings for graph command text.

use ::shared_model::Node;

/// Uses the qualified name when present, and always includes the start line.
pub fn describe_symbol_node(node: &Node) -> String {
    let name = if node.qualified_name.is_empty() {
        &node.name
    } else {
        &node.qualified_name
    };
    format!(
        "{} {name} ({}) — {}:{}",
        node.kind, node.language, node.file_path, node.start_line
    )
}
