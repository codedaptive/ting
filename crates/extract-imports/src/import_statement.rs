//! The `ImportStatement` struct: one import statement as written in the file.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

/// One import statement (SPEC rule 63). `names` and `from` are as written, with spaces and line breaks dropped
/// except one space each side of `as`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportStatement {
    /// The statement's first line, 1-based.
    pub line: u32,
    /// The whole statement as written, across lines.
    pub text: String,
    /// The names it imports.
    pub names: Vec<String>,
    /// Rust: always `Some`, the path before the last segment or brace group, empty when there is none. Python:
    /// `Some` for `from x import ...`, `None` for `import a, b`.
    pub from: Option<String>,
}
