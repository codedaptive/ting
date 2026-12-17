// codechi:test zut
//! Sibling tests for `is_word_name`: the pinned `/^[A-Za-z_]\w*$/` (f2b04c92 tree-sitter.ts:576, 589, 6502).

use super::is_word_name;

// tree-sitter.ts:576: a letter or `_`, then letters, digits or `_`.
#[test]
fn a_letter_or_underscore_then_word_characters_is_a_word_name() {
    assert!(is_word_name("store"));
    assert!(is_word_name("_tmp9"));
    assert!(is_word_name("X"));
}

// tree-sitter.ts:576: a leading digit, an empty text or a tuple index is no name.
#[test]
fn a_leading_digit_or_empty_text_is_not_a_word_name() {
    assert!(!is_word_name("0"));
    assert!(!is_word_name("9lives"));
    assert!(!is_word_name(""));
}

// tree-sitter.ts:576: `$`, `.` and `#` are outside `\w`, unlike the JS identifier shape.
#[test]
fn punctuation_outside_word_characters_is_not_a_word_name() {
    assert!(!is_word_name("$el"));
    assert!(!is_word_name("a.b"));
    assert!(!is_word_name("r#type"));
}

// tree-sitter.ts:576: JavaScript's `\w` is ASCII-only, so a non-ASCII letter does not match.
#[test]
fn a_non_ascii_letter_is_not_a_word_character() {
    assert!(!is_word_name("\u{e9}t\u{e9}"));
    assert!(!is_word_name("na\u{ef}ve"));
}
