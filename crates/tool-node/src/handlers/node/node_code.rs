use ::shared::Node;
use ::tool_support::folder::view_file_bytes;
use ::tool_support::project::IndexedProject;

use ::tool_support::handlers::node::is_config_leaf_node::is_config_leaf_node;

pub fn node_code(project: &IndexedProject, node: &Node) -> Option<String> {
    if is_config_leaf_node(node) {
        let key = [
            node.signature.as_deref().unwrap_or(""),
            &node.qualified_name,
            &node.name,
        ]
        .into_iter()
        .find(|s| !s.is_empty())
        .unwrap_or("");
        return Some(key.to_string());
    }
    let content = String::from_utf8_lossy(&view_file_bytes(project, &node.file_path)?).into_owned();
    let lines: Vec<&str> = content.split('\n').collect();
    let start = (node.start_line as usize).saturating_sub(1);
    let end = (node.end_line as usize).min(lines.len());
    Some(
        lines
            .get(start..end)
            .map(|l| l.join("\n"))
            .unwrap_or_default(),
    )
}
