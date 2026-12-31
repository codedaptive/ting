// codechi:test zit
//! Tests for `bracket_depth`.

use super::{bracket_depth, lex_rust_tokens};

#[test]
fn counts_the_deepest_nesting_of_any_delimiter() {
    assert_eq!(bracket_depth(&lex_rust_tokens("a b")), 0);
    assert_eq!(bracket_depth(&lex_rust_tokens("f(a[b{c}]) (d)")), 3);
}

#[test]
fn a_stray_close_does_not_lower_later_depth() {
    assert_eq!(bracket_depth(&lex_rust_tokens(")) ((x))")), 2);
}

#[test]
fn brackets_inside_literals_and_comments_do_not_count() {
    assert_eq!(bracket_depth(&lex_rust_tokens("\"(((\" // [[[\n '('")), 0);
}
