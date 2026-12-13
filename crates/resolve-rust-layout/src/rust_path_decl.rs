//! `RustPathDecl`: a `#[path = "…"] mod name;` declaration.

/// A `#[path = "…"] mod name;` declaration (fork 4fdda779 name-matcher.ts:10087-10098).
#[derive(Debug, Clone, PartialEq)]
pub struct RustPathDecl {
    /// The file it is written in; with `at`, the module it is declared in.
    pub file: String,
    /// The byte offset of its `mod` keyword.
    pub at: usize,
    pub name: String,
    /// The file it loads, from the project's root, read as the Rust Reference reads the attribute; `None` for one a
    /// `cfg_attr` sets, which the build's cfg decides, or one that leaves the project.
    pub target: Option<String>,
}
