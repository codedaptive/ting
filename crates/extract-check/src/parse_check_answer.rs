//! The `ParseCheckAnswer` enum: what a parse check says about one file.
//! No sibling test file: it is data with derived traits only, with no behaviour of its own a test could fail on.

use super::{ParseError, UnsupportedReason};

/// What `parse_check` says about one file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseCheckAnswer {
    /// The indexing grammar parsed the text with no error or missing node.
    Parses,
    /// The tree holds error or missing nodes, in document order.
    Errors(Vec<ParseError>),
    /// The grammar did not load, or the parser gave no tree.
    NoTree,
    /// The file is not checked with one grammar, for the reason given.
    Unsupported(UnsupportedReason),
}
