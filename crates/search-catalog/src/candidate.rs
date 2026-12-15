//! `Candidate`: a node a candidate source offers, before rescoring.

use ::shared_model::Language;
use ::shared_model::NodeKind;
use search_query::passes_field_filters;
use search_query::FieldFilters;

/// A node id and the score its source gave it (`|bm25|`, a LIKE grade, `1/(1+distance)`, 1 for filter-only, or the
/// best score so far for an exact-name supplement). The nodes themselves are read once, for the final list.
#[derive(Debug, Clone, PartialEq)]
pub struct Candidate {
    /// The node's id.
    pub id: String,
    /// The source's score.
    pub score: f64,
}

/// The kinds and languages (the options' merged with the query's) and the `path:`/`name:` filters of one search.
/// Empty kinds mean all unless `unknown_kind`; empty languages mean all. The fork's sources put kinds and languages
/// in SQL (`kind IN`, `language IN`) and page what the field filters let through (`readFilteredPage`,
/// queries.ts:1926-1945); here every source asks `admits` in its own order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CandidateFilters {
    /// Kinds to keep; empty keeps all unless `unknown_kind`.
    pub kinds: Vec<NodeKind>,
    /// A raw kind names no `NodeKind`; keep the kind filter on so only listed kinds pass. Defaults to false.
    pub unknown_kind: bool,
    /// Languages to keep; empty keeps all.
    pub languages: Vec<Language>,
    /// The `path:`/`name:` filters (lowercased), when the query has any.
    pub fields: Option<FieldFilters>,
}

impl CandidateFilters {
    /// Whether a node passes the kind, language and field filters (`passes_field_filters`). Empty kinds admit all
    /// only without `unknown_kind`; otherwise only listed kinds pass. Empty languages admit every language.
    pub fn admits(&self, kind: NodeKind, language: Language, name: &str, file_path: &str) -> bool {
        ((self.kinds.is_empty() && !self.unknown_kind) || self.kinds.contains(&kind))
            && (self.languages.is_empty() || self.languages.contains(&language))
            && self
                .fields
                .as_ref()
                .is_none_or(|f| passes_field_filters(name, file_path, f))
    }
}
