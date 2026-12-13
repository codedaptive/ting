//! Source-order clustering carries its whole members so a ceiling can shrink by definition before windowing.
use crate::{ExploreCluster, ExploreRange};
pub(crate) fn cluster_ranges(ranges: &[ExploreRange], gap: u32) -> Vec<ExploreCluster> {
    let mut clusters: Vec<ExploreCluster> = Vec::new();
    for r in ranges {
        if let Some(c) = clusters.last_mut().filter(|c| r.start <= c.end.saturating_add(gap)) {
            c.end = c.end.max(r.end);
            c.symbols.push(format!("{}({})", r.name, r.kind));
            c.score += r.importance;
            c.max_importance = c.max_importance.max(r.importance);
            c.has_spine |= r.spine;
            if c.spine_call_line.is_none() {
                c.spine_call_line = r.spine_call_line;
            }
            c.members.push(r.clone());
        } else {
            clusters.push(ExploreCluster {
                start: r.start,
                end: r.end,
                symbols: vec![format!("{}({})", r.name, r.kind)],
                score: r.importance,
                max_importance: r.importance,
                has_spine: r.spine,
                spine_call_line: r.spine_call_line,
                members: vec![r.clone()],
            });
        }
    }
    clusters
}
