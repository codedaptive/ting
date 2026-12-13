//! `Decl`: one declaration a parse found, by position.

use std::collections::BTreeSet;

/// A declaration the Rust or Swift parse found: what the attribute rules and the Swift grouping read. Only the
/// declarations those rules need are kept: Rust items marked as tests; Swift functions and initializers with a
/// `@Test` or `@main` attribute, and every Swift type, extension and protocol.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Decl {
    /// The 0-based row the declaration starts on.
    pub row: u32,
    /// Tree-sitter's UTF-8 byte column of the declaration's start (the index's `start_column`).
    pub col: u32,
    /// The declared name (`init` for a Swift initializer).
    pub name: String,
    /// A test attribute: Rust `#[test]`, `#[tokio::test]`, `#[a::b::test]`, `#[rstest]`; Swift `@Test`.
    pub test: bool,
    /// Swift's `@main`.
    pub main: bool,
    /// A nonlocal Swift type, extension or protocol: its type path (an extension's as written, prefixed with the path
    /// of what contains it). `None` for a declaration inside a code body, and for every Rust declaration.
    pub type_path: Option<String>,
    /// A Swift `extension`.
    pub extension: bool,
    /// A Swift protocol: the requirement names its body declares. `None` for everything else.
    pub requirements: Option<BTreeSet<String>>,
}
