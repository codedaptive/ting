//! `segment_owners`: the symbols that own the code lines of one changed range that is not a pure deletion.

use super::file_seeds::FileSeeds;
use super::innermost::innermost;
use super::span::Span;
use std::collections::BTreeSet;
use tool_support::queries_shared::LineRange;

/// The owners of `range`'s code lines (blast.ts:235-257). The range is cut at its breakpoints (every symbol
/// edge inside it and every set-aside line of `aside`), so a symbol contains all of a segment or none of it: a
/// range costs a segment per breakpoint, not a lookup per line. Each segment not set aside belongs to the
/// innermost of the symbols of `spans` containing it; a segment no symbol contains makes the file a seed.
pub(crate) fn segment_owners(
    mut spans: Vec<Span>,
    range: &LineRange,
    aside: &BTreeSet<u32>,
) -> FileSeeds {
    spans.sort_by_key(|s| s.start);
    let mut cuts = BTreeSet::from([range.start, range.end + 1]);
    for s in &spans {
        if s.start > range.start {
            cuts.insert(s.start);
        }
        if s.end + 1 <= range.end {
            cuts.insert(s.end + 1);
        }
    }
    for &n in aside {
        cuts.insert(n);
        cuts.insert(n + 1);
    }
    let points: Vec<u32> = cuts.into_iter().collect();
    let mut owned = FileSeeds::default();
    let mut active: Vec<&Span> = Vec::new();
    let mut next = 0;
    for pair in points.windows(2) {
        let from = pair[0];
        // Symbols starting at or before this segment, minus those that ended before it.
        while next < spans.len() && spans[next].start <= from {
            active.push(&spans[next]);
            next += 1;
        }
        active.retain(|s| s.end >= from);
        if aside.contains(&from) {
            continue;
        }
        if active.is_empty() {
            owned.file = true;
        }
        for s in innermost(&active) {
            owned.add(s.node.clone());
        }
    }
    owned
}
