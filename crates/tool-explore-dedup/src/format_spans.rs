//! Compact source pointers with a bounded tail.
use tool_explore_session::ExploreLineRange;
pub fn format_spans(spans: &[ExploreLineRange]) -> String {
    let mut text = spans
        .iter()
        .take(4)
        .map(|r| if r.start == r.end { format!("L{}", r.start) } else { format!("L{}-{}", r.start, r.end) })
        .collect::<Vec<_>>()
        .join(", ");
    if spans.len() > 4 {
        let n = spans.len() - 4;
        text.push_str(&format!(", +{n} more span{}", if n == 1 { "" } else { "s" }));
    }
    text
}
