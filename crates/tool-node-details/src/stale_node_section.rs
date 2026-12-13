//! `stale_node_section`: a symbol's section when its file differs on disk from its index record.

use ::shared::Node;
use ::tool_support::handlers::symbols::line_suffix;
use ::tool_support::project::IndexedProject;

use super::format_trail::format_trail;

/// The fork's `renderStaleNodeSection` (fork #1474) without its source: the indexed line range of a changed file may
/// point at other code, and lines read from disk are never shown beside the index's relationships. Leaving the source
/// out is SPEC-codegraph-server rule 55's fallback, used when the answer-level catch-up (`node_answer`) did not bring
/// the file level with the index. The location carries the fork's warning, then the signature when there is one,
/// then a notice that the source is left out and the file is listed as stale at the end of the answer, pointing to
/// Read for its current content. The trail (`format_trail`) follows. It takes no code option: no source of a changed
/// file is shown, whether or not the call asked for code.
pub fn stale_node_section(project: &IndexedProject, node: &Node) -> String {
    let mut lines = vec![
        format!("**{}** ({})", node.name, node.kind),
        String::new(),
        format!(
            "**Location:** {}{} — ⚠ as of the last index sync; the file has changed on disk since, so this line may be shifted",
            node.file_path,
            line_suffix(node.start_line)
        ),
    ];
    if let Some(signature) = node.signature.as_deref().filter(|s| !s.is_empty()) {
        lines.push(format!("**Signature:** `{signature}`"));
    }
    lines.push(String::new());
    lines.push(format!(
        "> ⚠ `{}` changed on disk since this index, so its source is left out and the file is listed as stale at the end. Read the file for its current content; the change is picked up on that project's next index sync.",
        node.file_path
    ));
    format!("{}{}", lines.join("\n"), format_trail(project, node))
}
