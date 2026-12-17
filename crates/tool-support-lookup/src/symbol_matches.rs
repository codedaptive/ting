//! `SymbolMatches`: the definitions a symbol argument names, and the note that goes with them.

use ::shared_model::Node;

/// What `find_all_symbols` returns (the fork's `{ nodes, note }`).
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolMatches {
    /// Every definition the name names, keepers before generated stubs.
    pub nodes: Vec<Node>,
    /// Text the answer ends with: the did-you-mean hint when `nodes` is empty and the search has near names, the
    /// aggregation note when more than one node matched, else empty. It starts with its own blank line.
    pub note: String,
}
