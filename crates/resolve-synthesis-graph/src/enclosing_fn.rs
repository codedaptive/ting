//! Function-kind line containment (fork 4fdda779, synth-utils.ts:enclosingFn and FN_KINDS).

use ::shared_model::{Node, NodeKind};

/// The latest-starting method, function or component containing `line`; the last node wins a start-line tie (4fdda779).
pub fn enclosing_fn(nodes_in_file: &[Node], line: u32) -> Option<&Node> {
    let mut best: Option<&Node> = None;
    for node in nodes_in_file {
        if !matches!(
            node.kind,
            NodeKind::Method | NodeKind::Function | NodeKind::Component
        ) || node.start_line > line
            || node.end_line < line
        {
            continue;
        }
        if best.is_none_or(|previous| node.start_line >= previous.start_line) {
            best = Some(node);
        }
    }
    best
}
