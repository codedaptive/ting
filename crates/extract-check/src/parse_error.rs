//! The `ParseError` struct: one error or missing node in a parse tree.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

/// One error or missing node in a parse tree, at its start position in the text the caller gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    /// 1-based line.
    pub line: u32,
    /// 0-based column in UTF-16 code units, the unit the index stores node columns in (`::kernel::textutil::col16`).
    pub col: u32,
    /// `syntax error` for an error node, `missing "<kind>"` for a node the parser inserted.
    pub message: String,
}
