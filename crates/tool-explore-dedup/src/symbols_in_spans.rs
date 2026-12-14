//! Distinct definition names overlapping withheld spans, in source input order.
use shared_model::{Node, NodeKind};
use tool_explore_session::ExploreLineRange;
pub fn symbols_in_spans(nodes: &[Node], spans: &[ExploreLineRange]) -> Vec<String> {
    let mut names = Vec::new();
    for n in nodes {
        if matches!(n.kind, NodeKind::Import | NodeKind::Export) {
            continue;
        }
        if spans.iter().any(|s| n.start_line <= s.end && n.end_line.max(n.start_line) >= s.start)
            && !names.contains(&n.name)
        {
            names.push(n.name.clone());
        }
    }
    names
}
