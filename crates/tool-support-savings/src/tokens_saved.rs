//! `TokensSaved`: one answer's tokens-saved estimate. No sibling test: a plain type; `count_tokens_saved_tests.rs`
//! proves what fills it.

use serde_json::Value;

/// What `count_tokens_saved` gives for one answer: the line a text answer opens with, and the JSON `saved` object.
pub struct TokensSaved {
    /// `[ccting] saved ≈ N tokens (estimate)` when the session's switch is on and the baseline is at least one token
    /// (server spec rules 24 and 27); `None` otherwise. A JSON answer never prints it.
    pub line: Option<String>,
    /// The `saved` object of rule 26: `files`, `baseline_chars`, `output_chars`, `baseline_tokens`, `output_tokens`,
    /// `tokens_saved`, `percent`, in that order, as plain integers.
    pub saved: Value,
}
