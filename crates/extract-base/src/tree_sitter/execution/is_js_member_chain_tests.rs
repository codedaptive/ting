// codechi:test zut
//! Sibling tests for `is_js_member_chain`: the pinned `/^[A-Za-z_$][\w$]*(?:\.[A-Za-z_$][\w$]*){n,}$/`
//! (f2b04c92 tree-sitter.ts:704, 6341, 6383).

use super::is_js_member_chain;

// tree-sitter.ts:6341 (`*`, no dot required): one identifier is a chain of zero dots.
#[test]
fn a_single_identifier_is_a_chain_with_no_dots_required() {
    assert!(is_js_member_chain("make", 0));
    assert!(is_js_member_chain("$x_1", 0));
}

// tree-sitter.ts:704 (`+`, one dot or more): a single identifier is not a dotted chain.
#[test]
fn one_dot_is_required_when_the_minimum_is_one() {
    assert!(is_js_member_chain("a.b", 1));
    assert!(!is_js_member_chain("a", 1));
}

// tree-sitter.ts:6383 (`{2,}`): two dots at least; `a.b` is too short.
#[test]
fn two_dots_are_required_when_the_minimum_is_two() {
    assert!(is_js_member_chain("$el._x.run", 2));
    assert!(!is_js_member_chain("a.b", 2));
}

// tree-sitter.ts:6341: a segment starts with a letter, `_` or `$`, never a digit.
#[test]
fn a_segment_cannot_start_with_a_digit() {
    assert!(!is_js_member_chain("a.1b", 0));
    assert!(!is_js_member_chain("1a", 0));
}

// tree-sitter.ts:6341: an empty segment, a call or any other character breaks the chain.
#[test]
fn an_empty_segment_or_punctuation_breaks_the_chain() {
    assert!(!is_js_member_chain("", 0));
    assert!(!is_js_member_chain("a..b", 0));
    assert!(!is_js_member_chain("a.b()", 0));
    assert!(!is_js_member_chain("a-b", 0));
}

// tree-sitter.ts:6341: JavaScript's `\w` is ASCII-only, so a non-ASCII letter is not an identifier character.
#[test]
fn a_non_ascii_letter_is_not_an_identifier_character() {
    assert!(!is_js_member_chain("caf\u{e9}", 0));
}
