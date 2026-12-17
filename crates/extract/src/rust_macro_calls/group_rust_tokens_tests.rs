// codechi:test zit
//! Tests for `group_rust_tokens`.

use super::{group_rust_tokens, lex_rust_tokens, RustToken, TokenKind};

/// The tree as text: a group as its delimiter and its children in brackets, any other token as written.
fn shape(source: &str, tokens: &[RustToken]) -> String {
    tokens
        .iter()
        .map(|token| match token.kind {
            TokenKind::Group(open) => {
                format!("{}<{}>", open as char, shape(source, &token.children))
            }
            _ => source[token.start..token.end].to_string(),
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[test]
fn nests_each_delimiter_kind_and_spans_the_closing_one() {
    let source = "f(a[b]{c}) d";
    let tree = group_rust_tokens(lex_rust_tokens(source));
    assert_eq!(shape(source, &tree), "f (<a [<b> {<c>> d");
    assert_eq!((tree[1].start, tree[1].end), (1, 10));
}

#[test]
fn drops_a_stray_close_and_runs_an_unclosed_group_to_the_end() {
    let source = "a) b(c";
    assert_eq!(
        shape(source, &group_rust_tokens(lex_rust_tokens(source))),
        "a b (<c>"
    );
}
