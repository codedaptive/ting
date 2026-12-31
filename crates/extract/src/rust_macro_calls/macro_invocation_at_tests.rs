// codechi:test rit
//! Tests for `macro_invocation_at`.

use super::{group_rust_tokens, lex_rust_tokens, macro_invocation_at, RustToken};

/// The parts of the invocation whose `!` is the first one in `source`, each as its tokens' text joined by spaces,
/// and the text of the token after the invocation.
fn parts(source: &str) -> Option<(Vec<String>, String)> {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let text = |tokens: &[RustToken]| {
        tokens
            .iter()
            .map(|token| &source[token.start..token.end])
            .collect::<Vec<_>>()
            .join(" ")
    };
    let bang = tree
        .iter()
        .position(|token| &source[token.start..token.end] == "!")?;
    let (parts, next) = macro_invocation_at(source, &tree, bang)?;
    Some((
        parts.into_iter().map(text).collect(),
        text(&tree[next.min(tree.len())..]),
    ))
}

#[test]
fn an_ordinary_macro_gives_its_whole_token_tree_with_any_delimiter() {
    for source in ["m!(a, b) z", "m![a, b] z", "m!{a, b} z"] {
        assert_eq!(
            parts(source),
            Some((vec!["a , b".to_string()], "z".to_string())),
            "source: {source}"
        );
    }
}

#[test]
fn macro_rules_gives_each_transcriber_and_no_pattern() {
    assert_eq!(
        parts("macro_rules! m { (p(x)) => { first() }; (q) => ( second() ); } z"),
        Some((
            vec!["first ()".to_string(), "second ()".to_string()],
            "z".to_string()
        ))
    );
}

#[test]
fn matches_gives_the_scrutinee_and_the_guard_only() {
    assert_eq!(
        parts("matches!(v.k(), A(x) | B if x.ok())"),
        Some((
            vec!["v . k ()".to_string(), "x . ok ()".to_string()],
            String::new()
        ))
    );
    assert_eq!(
        parts("matches!(v, A(x))"),
        Some((vec!["v".to_string()], String::new()))
    );
}

#[test]
fn routes_and_catchers_give_nothing() {
    assert_eq!(parts("routes![h()]"), Some((vec![], String::new())));
    assert_eq!(parts("catchers![h()]"), Some((vec![], String::new())));
}

#[test]
fn no_invocation_without_a_name_and_a_group() {
    assert_eq!(parts("#![allow(x)]"), None);
    assert_eq!(parts("if !(a) {}"), None);
    assert_eq!(parts("m! x"), None);
}
