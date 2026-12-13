//! `DartChainHead`: what a Dart chain starts from.

/// What a Dart chain starts from (fork `DartChainHead`, `name-matcher.ts:5434-5437`). Offsets are bytes into the
/// blanked code.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DartChainHead {
    /// A name (`x`, `Foo`, `foo(…)`, `Foo<T>(…)`), with the word written before it (`const`, `new`, `as`, `await`;
    /// empty for none) and where the name starts.
    Name { name: String, type_args: Vec<String>, call: bool, keyword: String, at: usize },
    /// A string literal.
    String,
    /// A parenthesized expression: where its `(` and `)` are.
    Paren { open: usize, close: usize },
}
