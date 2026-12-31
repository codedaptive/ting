//! Which indexer a cold-index run timed. A type with no behaviour has no sibling test.

/// The TypeScript fork or Ting.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The TypeScript CodeGraph fork Ting is measured against.
    Fork,
    /// Ting.
    Ting,
}
