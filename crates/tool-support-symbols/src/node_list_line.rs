//! `node_list_line`: one node in a callers or callees list.

use ::shared_model::Node;

use crate::line_suffix::line_suffix;

/// The fork's list entry (src/mcp/tools.ts, 4fdda779): call-site locations when supplied, otherwise the
/// declaration; a relationship label before the self-call marker when either applies.
pub fn node_list_line(node: &Node, label: Option<&str>, location: Option<&str>, recursive: bool) -> String {
    let via = label.map(|l| format!(" — via {l}")).unwrap_or_default();
    let itself = if recursive { " — calls itself" } else { "" };
    format!(
        "- {} ({}) - {}{}{via}{itself}",
        node.name,
        node.kind,
        node.file_path,
        location.map(str::to_string).unwrap_or_else(|| line_suffix(node.start_line))
    )
}
