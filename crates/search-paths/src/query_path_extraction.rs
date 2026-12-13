//! `QueryPathExtraction`: what `extract_query_paths` found in a query (the fork's query-paths.ts).

/// The file paths a query named, resolved against the indexed files, and the query without them.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct QueryPathExtraction {
    /// The query with resolved and clearly-path spans (and bound line ranges) removed, tokens joined by one space;
    /// the query unchanged when nothing was removed.
    pub stripped_query: String,
    /// Indexed file paths the query named, in order of appearance, deduplicated.
    pub pinned_files: Vec<String>,
    /// Path-shaped spans that resolved to nothing or to too many files (at most 4), stripped and reported.
    pub unresolved_path_spans: Vec<String>,
    /// Line spans anchored to pinned files, deduplicated.
    pub line_anchors: Vec<QueryLineAnchor>,
    /// Matches set aside because other matches of the same span define a symbol the query names.
    pub set_aside_matches: Vec<QuerySetAsideMatch>,
}

/// The files `span` (as the query wrote it, normalized) matched that define none of the symbols the query names,
/// while other matches do; surfaced so a set-aside file is visible, not silently dropped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuerySetAsideMatch {
    pub span: String,
    pub files: Vec<String>,
}

/// Lines `start..=end` (1-based, `start <= end`) of `file`, from `compiler.py:776`, `foo.ts:12-40`,
/// `foo.ts#L88-L120`, or prose next to a path (`lines 900-1003`). Kept only for a span that resolved to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QueryLineAnchor {
    pub file: String,
    pub start: u32,
    pub end: u32,
}
