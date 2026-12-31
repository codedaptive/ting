// codechi:test zut
//! Go: comments, raw strings, interpreted strings and rune literals.

use super::strip_go::strip_go;

#[test]
fn comments_go_and_raw_strings_stay_across_lines() {
    assert_eq!(
        strip_go("a // b\n`c // d\ne` /* f */"),
        "a     \n`c // d\ne`        "
    );
}

#[test]
fn an_interpreted_string_hides_markers_and_ends_at_a_newline() {
    assert_eq!(strip_go("\"// a\" // b"), "\"// a\"     ");
    assert_eq!(strip_go("\"a\n// b"), "\"a\n    ");
}

#[test]
fn a_rune_literal_hides_a_quote() {
    assert_eq!(strip_go("'\"' // c"), "'\"'     ");
}

#[test]
fn an_unclosed_raw_string_runs_to_the_end() {
    assert_eq!(strip_go("`abc // d"), "`abc // d");
}
