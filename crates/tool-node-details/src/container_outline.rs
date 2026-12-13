//! `container_outline`: a container symbol's members instead of its body.

use ::shared::Node;
use ::shared::NodeKind;
use ::graph::graph::traversal::GraphTraverser;
use ::tool_support::handlers::symbols::line_suffix;
use ::tool_support::project::IndexedProject;

/// The fork's `buildContainerOutline`: the node's direct children but imports and exports, by start line,
/// `**Members (<n>):**`, a blank line, then `- <name> (<kind>):<line>`, followed by an em dash and the signature in backticks when it has one.
/// Empty when it has no such child, so the caller falls back to the full source.
pub fn container_outline(project: &IndexedProject, node: &Node) -> String {
    let mut children: Vec<Node> = GraphTraverser::new(project.graph())
        .get_children(&node.id)
        .into_iter()
        .filter(|c| c.kind != NodeKind::Import && c.kind != NodeKind::Export)
        .collect();
    if children.is_empty() {
        return String::new();
    }
    children.sort_by_key(|c| c.start_line);
    let mut lines = vec![format!("**Members ({}):**", children.len()), String::new()];
    for child in &children {
        let signature = child
            .signature
            .as_deref()
            .filter(|s| !s.is_empty())
            .map(|s| format!(" — `{s}`"))
            .unwrap_or_default();
        lines.push(format!(
            "- {} ({}){}{signature}",
            child.name,
            child.kind,
            line_suffix(child.start_line)
        ));
    }
    lines.join("\n")
}
