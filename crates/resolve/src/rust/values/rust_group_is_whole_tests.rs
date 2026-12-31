// codechi:test zut
//! Sibling unit tests of `rust_group_is_whole`: the first group opened must close on the text's last character.

use super::rust_group_is_whole::rust_group_is_whole;

#[test]
fn zut_group_closing_at_the_end_is_whole() {
    for text in ["()", "(a, b)", "[1, 2]", "[[1], [2]]", "{\"x\"}", "(a[0]{b})"] {
        assert!(rust_group_is_whole(text), "{text}");
    }
}

#[test]
fn zut_group_closing_before_the_end_is_not_whole() {
    for text in ["(f)(a, b)", "[1, 2].len()", "(a) ", "{x}y"] {
        assert!(!rust_group_is_whole(text), "{text}");
    }
}

#[test]
fn zut_text_without_a_closed_group_is_not_whole() {
    for text in ["", "abc", "(a", "[[1]"] {
        assert!(!rust_group_is_whole(text), "{text}");
    }
}

#[test]
fn zut_a_stray_closer_cannot_end_a_group() {
    assert!(!rust_group_is_whole(")"));
    assert!(!rust_group_is_whole(")()"));
}
