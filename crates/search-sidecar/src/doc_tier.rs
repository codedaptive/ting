//! `DocTier`: where a node's postings are, as `search_docs.tier` records it.

/// The `tier` of a `search_docs` row, stored as its discriminant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DocTier {
    /// Live, posted in the base tier.
    Base = 0,
    /// Live, posted in the delta tier. Any base posting of the same id is stale.
    Delta = 1,
    /// Removed since the last rebuild (a tombstone): any posting of the id, in either tier, is stale. Kept rather
    /// than deleted because the base, which is never edited, may still post the id.
    Retired = 2,
}
