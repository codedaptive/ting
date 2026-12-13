//! `Place`: one place where a symbol's name is written (server spec rule 59).
//!
//! A plain data type, so it has no test; the integration tests in crates/tessera/tests/tools/xiu_references.rs read it
//! through `answer_references`.

/// A place of `references`: the name's span on one line and what wrote it there.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Place {
    /// The project-relative path of its file.
    pub file: String,
    /// The line, 1-based.
    pub line: u32,
    /// The name's first column, 0-based, in UTF-16 units.
    pub col: u32,
    /// The column just past the name.
    pub end_col: u32,
    /// `definition`, `import`, `use` or `test-name`.
    pub kind: &'static str,
    /// False when the name could not be pinned down or its edge is a guess (`is_guess`).
    pub verified: bool,
    /// True when its edge is a `calls` edge bound by name only (rule 50), which the completeness counts.
    pub name_only: bool,
    /// True when its edge is a `calls` edge: inline-check's call sites (server spec rule 64) are these.
    pub call: bool,
}
