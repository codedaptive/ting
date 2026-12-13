//! `DirectiveToken`: one token of a Dart directive.

/// A token of a directive between its keyword and its `;` (fork `DirectiveToken`, `dart-libraries.ts:196-200`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DirectiveToken {
    /// A string literal's value.
    Str(String),
    /// An identifier.
    Word(String),
    /// A configuration condition, `(dart.library.io)`.
    Condition,
    /// Any other character.
    Punctuation(char),
}
