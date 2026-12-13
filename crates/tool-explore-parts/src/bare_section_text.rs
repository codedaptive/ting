//! Selection prices bare gaps; optional gap names are funded only after source has fit.
use tool_explore_notes::join_parts_with_named_gaps;
use tool_explore_source::SourcePart;
pub fn bare_section_text(parts: &[SourcePart]) -> String {
    join_parts_with_named_gaps("", parts, &[], Some(0))
}
