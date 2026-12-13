//! `outside_count`: a suspect's mention count (fork orphans.ts `outsideCount`, `ownHits`).

use super::search_once::HitLines;
use tool_orphans_model::OrphanNode;

/// The distinct hit lines of `s`'s name outside `s`'s own span: its `mentionCount`, and above 0, `s` has a mention.
/// The own-span test is by line alone (the search reports lines), so a hit on a line `s` only starts or ends on counts
/// as inside.
pub(super) fn outside_count(hits: &HitLines, s: &OrphanNode) -> usize {
    let Some(by_path) = hits.get(&s.name) else {
        return 0;
    };
    let total: usize = by_path.values().map(|lines| lines.len()).sum();
    let own = match by_path.get(&s.path) {
        Some(lines) if s.start_line <= s.end_line => lines.range(s.start_line..=s.end_line).count(),
        _ => 0,
    };
    total - own
}
