use super::units::COLON;
use super::words::{is_ident_start, lower_slice};

/// The kind of statement position the token from `at` to `end` makes for what follows it: `Some(true)` for a case
/// label's `:`, `Some(false)` for `then`, `else` or `do`, `None` for anything else.
pub(crate) fn statement_position(s: &[u16], at: usize, end: usize) -> Option<bool> {
    let length = end - at;
    if length == 1 {
        return (s[at] == COLON).then_some(true);
    }
    if !(2..=4).contains(&length) {
        return None;
    }
    matches!(lower_slice(s, at, end).as_str(), "then" | "else" | "do").then_some(false)
}

/// Words that start a statement, for telling a conditional's branch holds statements rather than a type.
const STATEMENT_KEYWORDS: &[&str] =
    &["begin", "if", "while", "for", "repeat", "case", "try", "with", "raise", "inherited", "goto", "asm"];

/// Words a type can start with, so a name before `(` that is one of them starts no call.
const TYPE_KEYWORDS: &[&str] = &[
    "procedure",
    "function",
    "reference",
    "class",
    "record",
    "object",
    "interface",
    "array",
    "set",
    "file",
    "packed",
    "string",
    "type",
    "const",
    "var",
    "out",
];

/// What a branch's first word starts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum FirstWord {
    /// A statement's keyword.
    Statement,
    /// A name, which a call, an assignment or a lone statement can start with.
    Name,
    /// A type's keyword, a word that continues a statement, or `end`.
    Neither,
}

/// What the lowercased `word`, first in a branch, starts.
pub(crate) fn first_word(word: &str) -> FirstWord {
    if STATEMENT_KEYWORDS.contains(&word) {
        FirstWord::Statement
    } else if !TYPE_KEYWORDS.contains(&word) && !STATEMENT_CONTINUES.contains(&word) && word != "end" {
        FirstWord::Name
    } else {
        FirstWord::Neither
    }
}

/// Words a statement can't end with: a branch ending in one holds a statement's head or a part of an expression.
pub(crate) const STATEMENT_CONTINUES: &[&str] = &[
    "then", "do", "else", "of", "and", "or", "xor", "not", "div", "mod", "shl", "shr", "in", "is", "as", "to", "downto",
    "until", "goto", "on",
];

/// Whether a branch whose last token is `last` (a word lowercased, `0` for a number, else the token's text) ends where
/// a statement can: after `;`, `)`, `]`, `^`, a string, a number, or a word that continues no statement.
pub(crate) fn ends_statement(last: &str) -> bool {
    matches!(last, ";" | ")" | "]" | "^" | "'" | "0")
        || (last.encode_utf16().next().is_some_and(is_ident_start) && !STATEMENT_CONTINUES.contains(&last))
}

/// What a conditional's branch holds, as `statements_shape` reads it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    NotStatements,
    Statements,
    /// Statements ending with `;`.
    StatementsSemi,
    /// No code at all.
    Empty,
}
