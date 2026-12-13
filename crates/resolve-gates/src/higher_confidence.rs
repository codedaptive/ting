//! `higher_confidence`: the driver's ordinary candidate comparison.

use resolve_base_model::types::ResolvedRef;

/// The higher confidence wins; the first of two equal ones stays (the fork's `reduce`).
pub fn higher_confidence(
    best: Option<ResolvedRef>,
    next: Option<ResolvedRef>,
) -> Option<ResolvedRef> {
    match (best, next) {
        (Some(a), Some(b)) => Some(if b.confidence > a.confidence { b } else { a }),
        (a, b) => a.or(b),
    }
}
