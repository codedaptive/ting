// codechi:test zit
//! Tests for `find_macro_bodies`.

use super::{find_macro_bodies, group_rust_tokens, lex_rust_tokens};

/// Each body found in `source`, as its tokens' text joined by spaces.
fn bodies(source: &str) -> Vec<String> {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let mut found = Vec::new();
    find_macro_bodies(source, &tree, &mut found);
    found
        .into_iter()
        .map(|body| {
            body.iter()
                .map(|token| &source[token.start..token.end])
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect()
}

#[test]
fn finds_macros_at_item_level_and_in_bodies_at_any_depth() {
    assert_eq!(
        bodies("a!(x); static S: u8 = p::b![y]; fn f() { if c { d!{z} } } macro_rules! m { () => { w } }"),
        ["x", "y", "z", "w"]
    );
}

#[test]
fn leaves_nested_macros_to_the_reader_and_skips_attributes() {
    assert_eq!(bodies("outer!(inner!(x))"), ["inner ! (x)"]);
    assert_eq!(
        bodies("#[doc = include_str!(\"a\")] #![cfg(m!(x))] fn f() {}"),
        Vec::<String>::new()
    );
}

#[test]
fn finds_nothing_in_code_without_macros() {
    assert_eq!(bodies("fn f() { g(); x != y; }"), Vec::<String>::new());
}
