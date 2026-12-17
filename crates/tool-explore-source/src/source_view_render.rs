//! Slice only real lines, preserving their whitespace and original CR bytes.
use tool_support_text::number_source_lines;
use crate::{SourcePart, SourceView};
use tool_explore_session::ExploreLineRange;
impl SourceView<'_> {
    pub fn render(&self, range: ExploreLineRange) -> Option<SourcePart> {
        if range.start == 0 || range.end < range.start {
            return None;
        }
        let start = range.start as usize - 1;
        let end = range.end.min(self.line_count()) as usize;
        if start >= end {
            return None;
        }
        let slice = self.lines[start..end].join("\n");
        Some(SourcePart {
            range: ExploreLineRange { start: range.start, end: end as u32 },
            text: if self.numbered { number_source_lines(&slice, range.start) } else { slice },
        })
    }
}
