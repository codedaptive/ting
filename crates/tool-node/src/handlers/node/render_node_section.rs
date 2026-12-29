use ::shared::Node;
use ::tool_support::folder::SparseTop;
use ::tool_support::project::IndexedProject;

use super::container_kinds::CONTAINER_KINDS;
use super::container_outline::container_outline;
use super::format_node_details::format_node_details;
use super::format_trail::format_trail;
use super::is_file_stale_on_disk::is_file_stale_on_disk;
use super::node_code_under::node_code_under;
use super::stale_node_section::stale_node_section;

pub fn render_node_section(
    project: &IndexedProject,
    top: &SparseTop,
    node: &Node,
    include_code: bool,
) -> String {
    if is_file_stale_on_disk(project, top, &node.file_path) {
        return stale_node_section(project, node);
    }
    let mut outline = None;
    let mut code = None;
    if include_code {
        if CONTAINER_KINDS.contains(&node.kind) {
            outline = Some(container_outline(project, node)).filter(|o| !o.is_empty());
        }
        if outline.is_none() {
            code = node_code_under(project, top, node);
        }
    }
    format!(
        "{}{}",
        format_node_details(node, code.as_deref(), outline.as_deref()),
        format_trail(project, node)
    )
}
