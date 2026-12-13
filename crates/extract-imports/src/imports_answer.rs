//! The `ImportsAnswer` enum: what `imports` says about one file.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

use super::ImportStatement;

/// What `imports` says about one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImportsAnswer {
    /// Every import statement, in document order.
    Imports(Vec<ImportStatement>),
    /// The language is neither Rust nor Python.
    Unsupported,
}
