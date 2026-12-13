use crate::RawHit;
use std::cmp::Ordering;
use std::collections::HashMap;

/// Port of grep-core.ts `CappedHits.trim`'s comparator, including its UTF-16 `codeUnit` tie-break.
pub(super) fn capped_hits_compare(
    ranks: &HashMap<String, usize>,
    a: &(RawHit, usize),
    b: &(RawHit, usize),
) -> Ordering {
    ranks
        .get(&a.0.path)
        .copied()
        .unwrap_or(0)
        .cmp(&ranks.get(&b.0.path).copied().unwrap_or(0))
        .then_with(|| a.0.line.cmp(&b.0.line))
        .then_with(|| a.0.path.encode_utf16().cmp(b.0.path.encode_utf16()))
        .then_with(|| a.1.cmp(&b.1))
}
