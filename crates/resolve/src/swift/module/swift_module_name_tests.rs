// codechi:test zut
//! SwiftPM's c99name.

use super::swift_module_name;

#[test]
fn the_examples_of_the_rule() {
    assert_eq!(swift_module_name("mcp-benchmarker"), "mcp_benchmarker");
    assert_eq!(swift_module_name("a.b c"), "a_b_c");
    assert_eq!(swift_module_name("naïve+x"), "naïve_x");
    assert_eq!(swift_module_name("Util"), "Util");
    assert_eq!(swift_module_name("a½b"), "a_b");
    assert_eq!(swift_module_name("aⅣb"), "aⅣb");
}

#[test]
fn only_the_first_leading_digit_is_replaced() {
    assert_eq!(swift_module_name("1abc"), "_abc");
    assert_eq!(swift_module_name("12"), "_2");
    assert_eq!(swift_module_name("a1"), "a1");
}

#[test]
fn a_combining_mark_is_not_normalized() {
    assert_eq!(swift_module_name("i\u{0308}"), "i_");
    assert_eq!(swift_module_name("\u{ef}"), "\u{ef}");
}

#[test]
fn empty_stays_empty() {
    assert_eq!(swift_module_name(""), "");
}

#[test]
fn scripts_the_table_lists_are_kept() {
    assert_eq!(swift_module_name("日本語"), "日本語");
    assert_eq!(swift_module_name("Привет"), "Привет");
}
