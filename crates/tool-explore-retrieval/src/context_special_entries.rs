//! Exact filename and named-copybook entries gathered outside generic text scoring.
use search::search::rank::SearchResult;
use std::collections::HashSet;
#[derive(Default)]
pub(super) struct ContextSpecialEntries {
    pub files: Vec<SearchResult>,
    pub copybooks: Vec<SearchResult>,
    pub members: HashSet<String>,
}
