//! Select the first name-bearing line among the four lines beginning at the definition start, or fall back to its start.
use shared_model::Node;
use tool_explore_source::SourceView;
pub(crate) fn adaptive_signature_line(view: &SourceView<'_>, node: &Node) -> u32 {
    for offset in 0..4 {
        let line = node.start_line.saturating_add(offset);
        if view.line(line).is_some_and(|text| text.contains(&node.name)) {
            return line;
        }
    }
    node.start_line
}
