//! `DART_NON_TYPE_WORDS`: the Dart words that stand before a name without being its type.

/// Words that can stand before a Dart name without being its declared type (fork `name-matcher.ts:5420-5424`): the
/// declaration, statement and directive keywords a type-then-name reading of `final x`, `return x` or `on X` would
/// otherwise take for a type.
pub(crate) const DART_NON_TYPE_WORDS: [&str; 38] = [
    "final", "var", "late", "const", "required", "covariant", "static", "external", "return", "await", "yield",
    "throw", "new", "in", "is", "as", "case", "else", "if", "for", "while", "do", "switch", "assert", "this", "super",
    "get", "set", "operator", "async", "sync", "show", "hide", "typedef", "extends", "with", "implements", "on",
];
