// codechi:test zut
use super::regex_literal_end_at::regex_literal_end_at;

// Fork express.ts:439-456.
#[test]
fn zut_accepts_regex_after_punctuation_and_keyword() {
    assert_eq!(regex_literal_end_at("= /a/;", 2), Some(4));
    assert_eq!(regex_literal_end_at("return /a/", 7), Some(9));
    assert_eq!(regex_literal_end_at("value /a/", 6), None);
}

// Fork express.ts:439-443.
#[test]
fn zut_rejects_after_closing_delimiters_even_with_whitespace() {
    assert_eq!(regex_literal_end_at(")  /a/;", 3), None);
    assert_eq!(regex_literal_end_at("]\t/a/;", 2), None);
    assert_eq!(regex_literal_end_at("} /a/;", 2), None);
}

// Fork express.ts:439-443.
#[test]
fn zut_rejects_postfix_bang_but_accepts_prefix_bang() {
    assert_eq!(regex_literal_end_at("x! /a/;", 3), None);
    assert_eq!(regex_literal_end_at("$! /a/;", 3), None);
    assert_eq!(regex_literal_end_at(")! /a/;", 3), None);
    assert_eq!(regex_literal_end_at("]! /a/;", 3), None);
    assert_eq!(regex_literal_end_at("! /a/;", 2), Some(4));
}

// Fork express.ts:439-444.
#[test]
fn zut_rejects_postfix_increment_and_decrement() {
    assert_eq!(regex_literal_end_at("x++ /a/;", 4), None);
    assert_eq!(regex_literal_end_at("x-- /a/;", 4), None);
    assert_eq!(regex_literal_end_at("x+ /a/;", 3), Some(5));
}

// Fork express.ts:446-454.
#[test]
fn zut_class_and_escape_hide_slashes_and_offsets_are_bytes() {
    assert_eq!(regex_literal_end_at("/[a/b]/;", 0), Some(6));
    assert_eq!(regex_literal_end_at("/a\\/b/;", 0), Some(5));
    assert_eq!(regex_literal_end_at("/é/;", 0), Some(3));
}

// Fork express.ts:447-455.
#[test]
fn zut_requires_close_on_same_line() {
    assert_eq!(regex_literal_end_at("/abc\n/;", 0), None);
    assert_eq!(regex_literal_end_at("/abc", 0), None);
}

// Fork express.ts:369,455-456.
#[test]
fn zut_checks_flags_and_following_expression() {
    assert_eq!(regex_literal_end_at("/a/gi.test(x)", 0), Some(2));
    assert_eq!(regex_literal_end_at("/a/ && ok", 0), Some(2));
    assert_eq!(regex_literal_end_at("/a/x", 0), None);
    assert_eq!(regex_literal_end_at("/a/ + b", 0), None);
}

// Fork express.ts:445.
#[test]
fn zut_prefix_window_uses_utf16_units_and_safe_character_boundary() {
    assert_eq!(regex_literal_end_at("x                                /a/;", 33), Some(35));
    assert_eq!(regex_literal_end_at("日本 = /a/;", 9), Some(11));
    assert_eq!(regex_literal_end_at(concat!("x", "        ", "        ", "        ", "       ", "/a/;"), 94), None);
    assert_eq!(regex_literal_end_at(concat!("x", "        ", "        ", "        ", "        ", "/a/;"), 97), Some(99));
}
