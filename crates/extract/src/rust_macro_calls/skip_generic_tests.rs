// codechi:test rit
//! Tests for `skip_generic`.

use super::{group_rust_tokens, lex_rust_tokens, skip_generic};

/// The text left after skipping the generic that opens at the first `<`, and the calls read inside it.
fn after_generic(source: &str) -> (String, Vec<(usize, String)>) {
    let tree = group_rust_tokens(lex_rust_tokens(source));
    let open = tree
        .iter()
        .position(|token| &source[token.start..token.end] == "<")
        .expect("an opening <");
    let mut out = Vec::new();
    let rest = tree[skip_generic(source, &tree, open, &mut out)..]
        .iter()
        .map(|token| &source[token.start..token.end])
        .collect();
    (rest, out)
}

#[test]
fn skips_to_the_matching_close_through_nesting() {
    assert_eq!(after_generic("::<u8>::f").0, "::f");
    assert_eq!(after_generic("::<Vec<u8>>::f").0, "::f");
    assert_eq!(after_generic("::<Vec<Vec<u8>> >::f").0, "::f");
}

#[test]
fn an_arrow_closes_nothing() {
    assert_eq!(after_generic("::<fn() -> u8>(x)").0, "(x)");
}

#[test]
fn an_unclosed_generic_runs_to_the_end() {
    assert_eq!(after_generic("::<u8 f").0, "");
}

#[test]
fn reads_const_blocks_but_no_type_syntax() {
    assert_eq!(
        after_generic("::<{ g() }, [u8; N], fn(h()) -> u8>(x)"),
        ("(x)".to_string(), vec![(5, "g".to_string())])
    );
}
