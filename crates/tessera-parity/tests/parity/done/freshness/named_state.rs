//! The state an answer names, read from its text foot or its JSON members. A type with no behaviour has no sibling
//! test; text_state's and json_state's tests prove how it is filled.
use super::IndexLayer;

/// What one answer says about the index state it was read from (SPEC-ting-server rules 52 to 56).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NamedState {
    /// One per layer, top layer first; never empty.
    pub layers: Vec<IndexLayer>,
    /// The files the answer lists as stale, in its order.
    pub stale: Vec<String>,
    /// The 1-based line of the raw answer that names the state: the first `Index:` line, or the `"indexState"` line.
    pub line: usize,
    /// The completeness gives `incomplete-index` (rule 56).
    pub incomplete: bool,
    /// The read never settled: the completeness is cut short by the index changing during every read (rule 54).
    pub unsettled: bool,
}
