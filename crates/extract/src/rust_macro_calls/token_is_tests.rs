// codechi:test zit
//! Tests for `token_is`.

use super::{group_rust_tokens, lex_rust_tokens, token_is};

#[test]
fn compares_a_token_text_exactly() {
    let source = "a == (b)";
    let tree = group_rust_tokens(lex_rust_tokens(source));
    assert!(token_is(source, tree.get(1), "=="));
    assert!(!token_is(source, tree.get(1), "="));
    assert!(!token_is(source, tree.get(2), "("));
    assert!(!token_is(source, tree.get(3), "a"));
}
