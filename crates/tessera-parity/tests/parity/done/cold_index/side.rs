//! Which indexer a cold-index run timed. A type with no behaviour has no sibling test.

/// The TypeScript fork or Tessera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Side {
    /// The TypeScript CodeGraph fork Tessera is measured against.
    Fork,
    /// Tessera.
    Tessera,
}
