//! `JsonToken`: one token `next_json_token` reads.

/// A JSON token: punctuation, a string (its decoded UTF-16 units), a number (its source text), a keyword, or the
/// end of the text.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum JsonToken {
    OpenBrace,
    CloseBrace,
    OpenBracket,
    CloseBracket,
    Colon,
    Comma,
    String(Vec<u16>),
    Number(String),
    True,
    False,
    Null,
    End,
}
