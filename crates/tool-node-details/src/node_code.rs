//! `node_code`: a node's source lines as they are on disk now.

use ::server_core::projects::ProjectHandle;
use ::shared::Node;
use ::graph::disk::path_within_root;
use ::tool_support::project::IndexedProject;

use ::tool_support::handlers::node::is_config_leaf_node::is_config_leaf_node;

/// The fork's `getCode` (`ContextBuilder.extractNodeCode`): for a configuration key, its signature, qualified name
/// or name and never the value on disk (fork #383); otherwise lines `start_line..=end_line` of the file read now
/// (cut to the file's end), joined by `\n`. `None` when the file is outside the root or cannot be read. Bytes that
/// are not UTF-8 read as U+FFFD, as Node's `readFileSync(path, 'utf-8')` reads them.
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
    let path = path_within_root(project.root(), &node.file_path)?;
    let content = String::from_utf8_lossy(&std::fs::read(path).ok()?).into_owned();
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
