//! Render a selected inclusive span, reporting no line past the actual disk text.
use crate::{SourcePart, SourceView};
use tool_explore_session::ExploreLineRange;
pub fn render_source_range(content: &str, range: ExploreLineRange, numbered: bool) -> Option<SourcePart> {
    SourceView::new(content, numbered).render(range)
}
