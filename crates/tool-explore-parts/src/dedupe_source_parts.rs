//! Rebuild every narrowed source span from the same immutable file snapshot.
use crate::ClusterRender;
use tool_explore_dedup::{dedupe_range, merge_ranges};
use tool_explore_session::ExploreLineRange;
use tool_explore_source::{SourcePart, SourceView};
pub fn dedupe_source_parts(
    view: &SourceView<'_>,
    parts: &[SourcePart],
    served: &[ExploreLineRange],
) -> ClusterRender {
    let mut kept = Vec::new();
    let mut covered = Vec::new();
    for part in parts {
        let split = dedupe_range(part.range, served, 8);
        if split.covered.is_empty() {
            kept.push(part.clone());
            continue;
        }
        covered.extend(split.covered);
        kept.extend(split.emit.into_iter().filter_map(|r| view.render(r)));
    }
    ClusterRender { parts: kept, covered: merge_ranges(&covered), shrunk: false }
}
