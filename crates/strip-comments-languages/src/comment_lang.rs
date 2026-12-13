//! `CommentLang`: the languages `strip_comments_for_regex` knows.

/// A language whose comments `strip_comments_for_regex` can blank (fork `CommentLang`). Languages outside this list
/// are returned as they are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommentLang {
    /// `#` comments and triple-quoted strings.
    Python,
    /// `//`, `/* */`; single-quote strings.
    JavaScript,
    /// As JavaScript.
    TypeScript,
    /// `//`, `#`, `/* */`.
    Php,
    /// `#` comments and `=begin`/`=end` blocks.
    Ruby,
    /// `//`, `/* */`.
    Java,
    /// As Java.
    CSharp,
    /// As Java (the fork does not nest block comments here).
    Swift,
    /// `//`, `/* */`, backtick raw strings.
    Go,
    /// `//`, nested `/* */`.
    Rust,
    /// `//`, `/* */`.
    C,
    /// As C.
    Cpp,
    /// `%` line comments.
    Erlang,
}
