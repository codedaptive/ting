//! `render_node_section`: one symbol's section of a `node` answer.

use ::shared::Node;
use ::tool_support::project::IndexedProject;

use super::container_kinds::CONTAINER_KINDS;
use super::container_outline::container_outline;
use super::format_node_details::format_node_details;
use super::format_trail::format_trail;
use tool_node_file::is_file_stale_on_disk;
use super::node_code::node_code;
use super::stale_node_section::stale_node_section;

/// The fork's `renderNodeSection`: a node whose file still differs on disk from its index record gets
/// `stale_node_section`, the same under either `include_code` (rule 55's fallback, used when the answer-level
/// catch-up in `node_answer` did not bring the file level with the index); otherwise its details (`format_node_details`) with, under `include_code`, a
/// container's outline (`container_outline`) or, for a leaf or a container with no members, its source
/// (`node_code`), then its trail (`format_trail`).
pub fn render_node_section(project: &IndexedProject, node: &Node, include_code: bool) -> String {
    if is_file_stale_on_disk(project, &node.file_path) {
        return stale_node_section(project, node);
    }
    let mut outline = None;
    let mut code = None;
    if include_code {
        if CONTAINER_KINDS.contains(&node.kind) {
            outline = Some(container_outline(project, node)).filter(|o| !o.is_empty());
        }
        if outline.is_none() {
            code = node_code(project, node);
        }
    }
    format!(
        "{}{}",
        format_node_details(node, code.as_deref(), outline.as_deref()),
        format_trail(project, node)
    )
}
