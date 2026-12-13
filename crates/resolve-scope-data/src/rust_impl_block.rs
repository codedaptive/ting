//! `RustImplBlock`: an `impl` or `trait` block, as `read_rust_scopes` finds it.

/// An `impl` or `trait` block (the fork's `RustImplBlock`): its generic parameters, `where` clause and body.
#[derive(Debug, Clone, PartialEq)]
pub struct RustImplBlock {
    /// Offset of the keyword.
    pub at: usize,
    /// A `trait` block, else an `impl`.
    pub is_trait: bool,
    /// The text between its generic parameters' brackets (`""` for none).
    pub generics: String,
    /// Its `where` clause's text after `where` (`""` for none).
    pub where_clause: String,
    /// Its body's `{` …
    pub from: usize,
    /// … and `}`.
    pub to: usize,
}
