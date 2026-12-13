//! Constant-time exact rendered span price, excluding the final join newline.
use crate::SourceView;
pub fn rendered_span_cost(view: &SourceView<'_>, start: u32, end: u32) -> usize {
    let start = start.max(1);
    let end = end.min(view.line_count());
    if end < start {
        return 0;
    }
    (view.cost_prefix[end as usize] - view.cost_prefix[start as usize - 1]).saturating_sub(1)
}
