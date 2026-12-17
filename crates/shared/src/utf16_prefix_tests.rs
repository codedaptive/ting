// codechi:test zut
//! `utf16_prefix`: JavaScript's `text.slice(0, units)`, in UTF-16 code units.

use super::utf16_prefix;

#[test]
fn zut_counts_utf16_code_units_as_a_js_slice_does() {
    assert_eq!(utf16_prefix("abcdef", 3), "abc");
    assert_eq!(utf16_prefix("abc", 10), "abc");
    assert_eq!(utf16_prefix("", 4), "");
    // 'é' is one unit, '🌿' two.
    assert_eq!(utf16_prefix("é🌿x", 3), "é🌿");
    assert_eq!(utf16_prefix("é🌿x", 4), "é🌿x");
}

#[test]
fn zut_stops_before_a_pair_the_limit_would_split() {
    // JS would keep a lone high surrogate; a Rust string cannot hold one.
    assert_eq!(utf16_prefix("a🌿", 2), "a");
}
