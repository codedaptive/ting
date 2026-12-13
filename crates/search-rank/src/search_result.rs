//! `SearchResult`: one hit of a node search.

use ::shared::Node;

/// A node and its score (the fork's `SearchResult`, types.ts). The score orders results and means nothing alone: an
/// FTS hit starts from `|bm25|`, a LIKE, fuzzy or filter-only hit from a fixed value of at most 1, and every hit of a
/// non-empty query gets the rescoring bonuses on top (`search_score`).
#[derive(Debug, Clone, PartialEq)]
pub struct SearchResult {
    /// The node.
    pub node: Node,
    /// Its score; higher ranks first.
    pub score: f64,
}
