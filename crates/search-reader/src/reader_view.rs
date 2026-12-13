//! `ReaderView`: the state of the sidecar a reader answers from.

use std::collections::HashSet;

use super::tier_index::TierIndex;
use search_sidecar::SearchMeta;

/// One consistent reading of the sidecar: its meta row, the tiers of those generations, and which ids each tier may
/// answer for. A base hit counts only when its id is not in `retired`; a delta hit only when its id is in
/// `delta_live`. Both sets are small: they hold only what syncs changed since the last rebuild.
pub(super) struct ReaderView {
    /// The meta row this view was read at.
    pub(super) meta: SearchMeta,
    /// The base tier of `meta.base_generation`; `None` before the first rebuild.
    pub(super) base: Option<TierIndex>,
    /// The delta tier; `None` when its file does not exist.
    pub(super) delta: Option<TierIndex>,
    /// Ids whose live row is in the delta tier.
    pub(super) delta_live: HashSet<String>,
    /// Ids whose base postings are stale: every row not in the base tier (delta or retired).
    pub(super) retired: HashSet<String>,
}
