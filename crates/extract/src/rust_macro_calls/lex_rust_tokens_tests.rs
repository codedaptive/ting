// codechi:test zit
//! Tests for `lex_rust_tokens`.

use super::{lex_rust_tokens, TokenKind};

fn lexed(source: &str) -> Vec<(TokenKind, &str)> {
    lex_rust_tokens(source)
        .into_iter()
        .map(|token| (token.kind, &source[token.start..token.end]))
        .collect()
}

#[test]
fn reads_names_keywords_literals_and_delimiters() {
    use TokenKind::*;
    assert_eq!(
        lexed("let x = a::f(true, \"s\")[0];"),
        vec![
            (Keyword, "let"),
            (Ident, "x"),
            (Punct, "="),
            (Ident, "a"),
            (Punct, "::"),
            (Ident, "f"),
            (Open(b'('), "("),
            (Literal, "true"),
            (Punct, ","),
            (Literal, "\"s\""),
            (Close, ")"),
            (Open(b'['), "["),
            (Literal, "0"),
            (Close, "]"),
            (Punct, ";"),
        ]
    );
}

#[test]
fn keeps_union_and_raw_names_as_names() {
    use TokenKind::*;
    assert_eq!(
        lexed("union r#fn macro_rules"),
        vec![(Ident, "union"), (Ident, "r#fn"), (Ident, "macro_rules")]
    );
}

#[test]
fn reads_multi_character_operators_as_one_token() {
    let texts: Vec<_> = lexed("a == b || c => d |= e ..= f")
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert_eq!(
        texts,
        ["a", "==", "b", "||", "c", "=>", "d", "|=", "e", "..=", "f"]
    );
}

#[test]
fn keeps_method_and_range_dots_out_of_numbers() {
    use TokenKind::*;
    assert_eq!(
        lexed("42.len()")[..3],
        [(Literal, "42"), (Punct, "."), (Ident, "len")]
    );
    assert_eq!(
        lexed("0..2"),
        vec![(Literal, "0"), (Punct, ".."), (Literal, "2")]
    );
    assert_eq!(lexed("1.5e3"), vec![(Literal, "1.5e3")]);
    assert_eq!(
        lexed("x.0.m")[..3],
        [(Ident, "x"), (Punct, "."), (Literal, "0")]
    );
}

#[test]
fn reads_lifetimes_metavariables_and_a_lone_dollar() {
    use TokenKind::*;
    assert_eq!(
        lexed("'a 'é $crate $x $("),
        vec![
            (Lifetime, "'a"),
            (Lifetime, "'é"),
            (Meta, "$crate"),
            (Meta, "$x"),
            (Punct, "$"),
            (Open(b'('), "(")
        ]
    );
}

#[test]
fn drops_comments_including_nested_blocks_holding_multibyte_text() {
    let texts: Vec<_> = lexed("a // b\n/* c /* é */ d */ e /// f\n g")
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert_eq!(texts, ["a", "e", "g"]);
}
