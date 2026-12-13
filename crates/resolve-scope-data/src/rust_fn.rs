//! `RustFn`: a function with a body, as `read_rust_scopes` finds it.

/// A function with a body (the fork's `RustFn`): its generic parameters and `where` clause, and the span its
/// parameters are bound in. Offsets are bytes of the blanked text.
#[derive(Debug, Clone, PartialEq)]
pub struct RustFn {
    /// Offset of the `fn` keyword.
    pub at: usize,
    /// The text between its generic parameters' brackets (`""` for none).
    pub generics: String,
    /// Its `where` clause's text after `where` (`""` for none).
    pub where_clause: String,
    /// From its parameter list's `(` …
    pub from: usize,
    /// … to its body's `}`.
    pub to: usize,
    /// Its parameter list's `)`.
    pub params_end: usize,
    /// Its body's `{`.
    pub body: usize,
}
