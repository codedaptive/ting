/// A token spanning `start..end` bytes of the source. A closed `Group` spans its delimiters and holds the tokens
/// between them in `children`; an unclosed one spans only its opening delimiter. Every other kind has no children.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RustToken {
    pub(crate) kind: TokenKind,
    pub(crate) start: usize,
    pub(crate) end: usize,
    pub(crate) children: Vec<RustToken>,
}

/// The kind of one lexed token. `Open` and `Close` come from the lexer only; grouping turns each `Open` and its
/// tokens up to the matching `Close` into one `Group`. The byte in `Open` and `Group` is the opening delimiter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum TokenKind {
    /// A name, raw names (`r#type`) and `union`/`macro_rules` included.
    Ident,
    /// The name `matches` at an invocation (`matches!`) that names the source's own `macro_rules! matches` in
    /// scope, not std's (`mark_shadowed_matches` has the scope rule). Set after lexing; the lexer gives `Ident`.
    ShadowedMacro,
    /// A strict keyword (`fn`, `let`, `self`, `await`, ...).
    Keyword,
    /// A string, raw or byte string, char, number, `true` or `false`.
    Literal,
    /// `'a`, a lifetime or a loop label.
    Lifetime,
    /// `$name`, a `macro_rules!` metavariable (`$crate` included).
    Meta,
    /// An operator or separator, multi-character ones (`::`, `=>`, `==`, `||`) as one token.
    Punct,
    Open(u8),
    Close,
    Group(u8),
}

/// True when `items[at]` exists and its text in `source` is one of `texts`.
pub(super) fn token_in(source: &str, items: &[RustToken], at: usize, texts: &[&str]) -> bool {
    texts
        .iter()
        .any(|text| token_is(source, items.get(at), text))
}

/// True when `token` exists and its text in `source` is `text`. A closed group's text spans its delimiters, so a
/// closed group never equals a punctuation or a word; an unclosed group's text is its opening delimiter alone.
pub(crate) fn token_is(source: &str, token: Option<&RustToken>, text: &str) -> bool {
    token.is_some_and(|token| &source[token.start..token.end] == text)
}

/// True when `items[at]` is a keyword token written as `word`.
pub(super) fn keyword_at(source: &str, items: &[RustToken], at: usize, word: &str) -> bool {
    items
        .get(at)
        .is_some_and(|token| token.kind == TokenKind::Keyword)
        && token_in(source, items, at, &[word])
}
