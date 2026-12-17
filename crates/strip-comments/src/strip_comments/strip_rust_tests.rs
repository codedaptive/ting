// codechi:test zut
//! Rust: nested block comments, line comments, strings and character literals.

use super::strip_rust::strip_rust;

#[test]
fn block_comments_nest() {
    assert_eq!(strip_rust("/* a /* b */ c */ d"), "                  d");
}

#[test]
fn an_unclosed_nested_block_runs_to_the_end() {
    assert_eq!(strip_rust("x /* a /* b */ c"), "x               ");
}

#[test]
fn strings_span_lines_and_hide_markers() {
    assert_eq!(strip_rust("\"a // b\nc\" // d"), "\"a // b\nc\"     ");
}

#[test]
fn a_character_literal_hides_a_quote() {
    assert_eq!(strip_rust("'\"' // c"), "'\"'     ");
}
