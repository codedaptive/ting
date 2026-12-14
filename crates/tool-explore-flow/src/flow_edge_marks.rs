//! `flow_edge_marks`: a flow edge's uncertainty marks as they end its line (SPEC rules 49 and 50).
use ::shared_model::{Edge, Node};
use tool_support_edges::{edge_marks_text, mark_edge};

/// `""` when the edge carries no mark; otherwise one space and the marks (`[name only]`, `[low confidence <n>]`),
/// judged from the edge and the files of its source and target nodes.
pub fn flow_edge_marks(edge: &Edge, source: &Node, target: &Node) -> String {
    let marks = edge_marks_text(&mark_edge(
        edge.kind,
        edge.metadata.as_ref(),
        Some(&source.file_path),
        Some(&target.file_path),
    ));
    if marks.is_empty() {
        marks
    } else {
        format!(" {marks}")
    }
}
