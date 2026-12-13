//! `SearchHits`: what one text-mention search returned (fork orphans.ts `OrphansIO.search`'s result).

use super::TextHit;

/// One search's answer.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SearchHits {
    /// The hits kept, one per matching line.
    pub hits: Vec<TextHit>,
    /// True when hits past the search's cap were dropped.
    pub truncated: bool,
    /// How many indexed files the search could not read.
    pub unread: usize,
}
