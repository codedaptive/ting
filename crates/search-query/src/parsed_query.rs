//! `ParsedQuery`: a raw search query split into field filters and free text (the fork's query-parser.ts).

use ::shared_model::Language;
use ::shared_model::NodeKind;

/// What `parse_query` makes of a raw query. Each filter list keeps the order and repeats the query had.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ParsedQuery {
    /// The free-text part, for FTS and LIKE; the unfiltered tokens joined by one space. May be empty.
    pub text: String,
    /// `kind:` values (OR'd).
    pub kinds: Vec<NodeKind>,
    /// `lang:` / `language:` values, lowercased (OR'd).
    pub languages: Vec<Language>,
    /// `path:` values, verbatim: case-insensitive substrings of the file path (OR'd).
    pub path_filters: Vec<String>,
    /// `name:` values, verbatim: case-insensitive substrings of the node name (OR'd).
    pub name_filters: Vec<String>,
}
