//! Definition starts absent from every source span actually delivered.
use crate::ElidedSymbolRef;
use tool_explore_session::{ranges_cover, ExploreLineRange};
pub fn symbols_not_in_ranges(candidates: &[ElidedSymbolRef], ranges: &[ExploreLineRange]) -> Vec<ElidedSymbolRef> {
    let mut out: Vec<ElidedSymbolRef> = Vec::new();
    for n in candidates {
        // With no ranges the fork returns the complete input, including repeated labels.
        if !ranges.is_empty() && (ranges_cover(ranges, n.start_line) || out.iter().any(|s| s.name == n.name)) {
            continue;
        }
        out.push(n.clone());
    }
    out.sort_by_key(|n| n.start_line);
    out
}
