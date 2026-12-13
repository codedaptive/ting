//! `TierIndex`: one tier's postings as a reader holds them.

use corpus_kit::engine::BM25Weighting;
use corpus_kit::engine::InvertedIndex;
use std::collections::HashMap;
use std::collections::HashSet;

/// An in-memory snapshot of a base or delta tier, loaded through the Kit's `build_index`. A reader loads a new
/// snapshot when the tier's generation changes; later writes or deletion of the file do not alter this one.
pub(super) struct TierIndex {
    /// The Kit's built postings, including zero-impact postings.
    pub(super) index: InvertedIndex,
    /// The term-to-id map returned with the built index.
    pub(super) terms: HashMap<String, u32>,
    /// The term map's keys with at least one FTS5 token, sorted ascending by UTF-8 bytes for prefix ranges.
    /// Format-1/2 padding uses the tokenless term " "; format 3 adds no padding.
    pub(super) vocabulary: Vec<String>,
}

/// Every term in `tier` that starts with `prefix`, in ascending byte order.
pub(super) fn tier_terms_with_prefix(tier: &TierIndex, prefix: &str) -> Vec<String> {
    tier.vocabulary[tier
        .vocabulary
        .partition_point(|term| term.as_str() < prefix)..]
        .iter()
        .take_while(|term| term.starts_with(prefix))
        .cloned()
        .collect()
}

/// The item ids in `tier` that hold, for every list in `term_lists`, at least one of its terms. Each list's
/// `query_pairs` feeds an `exhaustive_scan` with no result limit, so every posting counts even when its impact is
/// zero. The lists' match sets are intersected; no lists or a list with no known terms matches nothing. Stale ids
/// are the caller's to drop.
pub(super) fn tier_matches(tier: &TierIndex, term_lists: &[Vec<String>]) -> HashSet<String> {
    let mut matched: Option<HashSet<String>> = None;
    for terms in term_lists {
        let pairs = BM25Weighting::query_pairs(terms, &tier.terms);
        let ids: HashSet<String> = tier
            .index
            .exhaustive_scan(&pairs, usize::MAX)
            .into_iter()
            .map(|hit| hit.item_id)
            .collect();
        let next = match matched {
            None => ids,
            Some(so_far) => so_far.into_iter().filter(|id| ids.contains(id)).collect(),
        };
        if next.is_empty() {
            return next;
        }
        matched = Some(next);
    }
    matched.unwrap_or_default()
}
