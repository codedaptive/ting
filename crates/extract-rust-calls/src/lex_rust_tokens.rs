//! `lex_rust_tokens`: Rust source as a flat list of tokens, in one linear pass, comments and whitespace dropped.

use super::literals::block_comment_end;
use super::{quoted_literal_end, RustToken, TokenKind};

/// Strict keywords. `union` and `macro_rules` stay names: `set.union(..)` is a method call.
const KEYWORDS: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "Self", "static", "struct", "super", "trait", "type", "unsafe", "use",
    "where", "while",
];
/// Operators read as one token, longest first, so `==` is never `=` and `||` never `|`.
const PUNCTUATION: &[&str] = &[
    "<<=", ">>=", "...", "..=", "::", "->", "=>", "==", "!=", "<=", ">=", "&&", "||", "+=", "-=",
    "*=", "/=", "%=", "^=", "&=", "|=", "<<", ">>", "..",
];

/// Every token of `source` in order. Delimiters come as `Open` and `Close`; strings, chars and numbers as one
/// `Literal` each, so nothing inside them is ever read as code.
pub(crate) fn lex_rust_tokens(source: &str) -> Vec<RustToken> {
    let bytes = source.as_bytes();
    let mut tokens = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        if bytes[at].is_ascii_whitespace() {
            at += 1;
            continue;
        }
        if source[at..].starts_with("//") {
            at = source[at..]
                .find('\n')
                .map_or(bytes.len(), |found| at + found);
            continue;
        }
        if source[at..].starts_with("/*") {
            at = block_comment_end(source, at);
            continue;
        }
        let after_dot = tokens
            .last()
            .is_some_and(|token: &RustToken| &source[token.start..token.end] == ".");
        let (kind, end) = token_at(source, at, after_dot);
        tokens.push(RustToken {
            kind,
            start: at,
            end,
            children: Vec::new(),
        });
        at = end;
    }
    tokens
}

/// The token starting at `at`; `after_dot` when the token before it is a `.`, where digits are a tuple index.
fn token_at(source: &str, at: usize, after_dot: bool) -> (TokenKind, usize) {
    if let Some(end) = quoted_literal_end(source, at) {
        return (TokenKind::Literal, end);
    }
    let bytes = source.as_bytes();
    let first = bytes[at];
    if first == b'\'' {
        let end = name_end(bytes, at + 1);
        return (
            if end > at + 1 {
                TokenKind::Lifetime
            } else {
                TokenKind::Punct
            },
            end,
        );
    }
    if first.is_ascii_digit() {
        return (TokenKind::Literal, number_end(bytes, at, after_dot));
    }
    if first == b'$' {
        let end = name_end(bytes, at + 1);
        return (
            if end > at + 1 {
                TokenKind::Meta
            } else {
                TokenKind::Punct
            },
            end,
        );
    }
    if is_name_byte(first) {
        let start = if source[at..].starts_with("r#") {
            at + 2
        } else {
            at
        };
        let end = name_end(bytes, start);
        return (word_kind(&source[at..end]), end);
    }
    match first {
        b'(' | b'[' | b'{' => (TokenKind::Open(first), at + 1),
        b')' | b']' | b'}' => (TokenKind::Close, at + 1),
        _ => {
            let length = PUNCTUATION
                .iter()
                .find(|punct| source[at..].starts_with(*punct))
                .map_or(1, |punct| punct.len());
            (TokenKind::Punct, at + length)
        }
    }
}

/// Any byte of a non-ASCII character counts as part of a name, as Rust allows Unicode identifiers.
fn is_name_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_' || byte >= 0x80
}

fn name_end(bytes: &[u8], from: usize) -> usize {
    from + bytes[from..]
        .iter()
        .take_while(|&&byte| is_name_byte(byte))
        .count()
}

/// Digits, suffixes and hex letters (`0xFFu8`), and a decimal point only when a digit follows it, so `42.len()`
/// and `0..2` keep their dots. Right after a `.` (`tuple_index`) the digits are a tuple index and take no decimal
/// point, so `x.0.1` is two links, not the number `0.1`.
fn number_end(bytes: &[u8], at: usize, tuple_index: bool) -> usize {
    let mut end = at;
    while end < bytes.len() {
        let decimal_point = !tuple_index
            && bytes[end] == b'.'
            && bytes.get(end + 1).is_some_and(u8::is_ascii_digit);
        if !(bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_' || decimal_point) {
            break;
        }
        end += 1;
    }
    end
}

fn word_kind(word: &str) -> TokenKind {
    match word {
        "true" | "false" => TokenKind::Literal,
        _ if KEYWORDS.contains(&word) => TokenKind::Keyword,
        _ => TokenKind::Ident,
    }
}
