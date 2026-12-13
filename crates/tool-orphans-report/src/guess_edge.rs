//! `GuessEdge`: an incoming edge that only guesses the symbol is used.

/// The fork's `GuessEdge`: a name-only or low-confidence edge into a guessed symbol, from `source` (named
/// `source_name`, in `source_path`) at `line`, with the resolver's `resolvedBy` and `confidence` when it recorded them.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GuessEdge {
    pub source: String,
    pub source_name: String,
    pub source_path: String,
    pub line: u32,
    pub kind: String,
    pub resolved_by: Option<String>,
    pub confidence: Option<f64>,
}
