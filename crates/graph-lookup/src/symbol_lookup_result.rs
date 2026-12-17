//! `SymbolLookupResult`: the definitions a symbol query names.

use ::shared_model::Node;

/// What `lookup_symbol_nodes` returns.
#[derive(Debug, Clone, PartialEq)]
pub struct SymbolLookupResult {
    /// Every definition the query names, keepers before generated stubs.
    pub nodes: Vec<Node>,
    /// The query named more than one distinct definition (file and qualified name). A caller that aggregates
    /// over all of them must say so: an aggregate presented as one symbol's answer is the over-reporting failure.
    pub ambiguous: bool,
}
