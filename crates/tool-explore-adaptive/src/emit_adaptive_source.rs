//! Emit selected bodies and capped signatures in source order, without changing the disk bytes of real spans.
use crate::{adaptive_signature, adaptive_signature_line, AdaptiveBodies, AdaptiveSource};
use shared_model::Node;
use tool_explore_notes::elided_body_note;
use tool_explore_session::ExploreLineRange;
use tool_explore_source::{SourcePart, SourceView};
pub(crate) fn emit_adaptive_source(
    path: &str,
    view: &SourceView<'_>,
    symbols: &[&Node],
    bodies: &AdaptiveBodies,
    signature_limit: usize,
    numbered: bool,
) -> AdaptiveSource {
    let mut parts = Vec::new();
    let mut covered_until = 0;
    let mut signatures = 0;
    let mut dropped = 0;
    for &node in symbols {
        if node.start_line <= covered_until {
            continue;
        }
        if bodies.ids.contains(&node.id) {
            if let Some(part) = view.render(ExploreLineRange { start: node.start_line, end: node.end_line }) {
                covered_until = part.range.end;
                parts.push(part);
            }
            continue;
        }
        if let Some(spans) = bodies.windows.get(&node.id) {
            parts.extend(window_parts(path, view, node, spans));
            covered_until = node.end_line;
            continue;
        }
        let line = adaptive_signature_line(view, node);
        if line <= covered_until {
            continue;
        }
        if signatures >= signature_limit {
            dropped += 1;
            continue;
        }
        if let Some(part) = adaptive_signature(view, line, numbered) {
            parts.push(part);
            signatures += 1;
        }
    }
    AdaptiveSource { parts, focused: !bodies.ids.is_empty() || !bodies.windows.is_empty(), dropped }
}
fn window_parts(path: &str, view: &SourceView<'_>, node: &Node, spans: &[ExploreLineRange]) -> Vec<SourcePart> {
    let mut parts = Vec::new();
    for (i, &range) in spans.iter().enumerate() {
        if let Some(mut part) = view.render(range) {
            let hole_end =
                spans.get(i + 1).map_or(node.end_line.min(view.line_count()), |next| next.start.saturating_sub(1));
            if hole_end > range.end {
                part.text.push_str(&elided_body_note(path, &node.name, range.end + 1, hole_end));
            }
            parts.push(part);
        }
    }
    parts
}
