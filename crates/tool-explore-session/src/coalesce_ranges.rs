//! Coalesce spans, keeping only the largest when a bound forces under-reporting.
use crate::ExploreLineRange;
pub fn coalesce_ranges(ranges: &[ExploreLineRange], max: usize) -> (Vec<ExploreLineRange>, bool) {
    let mut valid: Vec<_> = ranges.iter().copied().filter(|r| r.start >= 1 && r.end >= r.start).collect();
    valid.sort_by_key(|r| (r.start, r.end));
    let mut merged: Vec<ExploreLineRange> = Vec::new();
    for r in valid {
        if let Some(last) = merged.last_mut().filter(|last| r.start <= last.end.saturating_add(1)) {
            last.end = last.end.max(r.end);
        } else {
            merged.push(r);
        }
    }
    let truncated = merged.len() > max;
    if truncated {
        merged.sort_by(|a, b| (b.end - b.start).cmp(&(a.end - a.start)).then(a.start.cmp(&b.start)));
        merged.truncate(max);
        merged.sort_by_key(|r| r.start);
    }
    (merged, truncated)
}
