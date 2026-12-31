// codechi:test zut
use super::*;
use std::cmp::Ordering;

#[test]
fn orders_by_utf16_units_not_bytes() {
    assert_eq!(compare_code_units("\u{1F600}", "\u{FF61}"), Ordering::Less);
    assert_eq!(compare_code_units("\u{FF61}", "\u{1F600}"), Ordering::Greater);
}

#[test]
fn ascii_prefix_and_equal_strings() {
    assert_eq!(compare_code_units("a", "b"), Ordering::Less);
    assert_eq!(compare_code_units("Z", "a"), Ordering::Less);
    assert_eq!(compare_code_units("ab", "a"), Ordering::Greater);
    assert_eq!(compare_code_units("same", "same"), Ordering::Equal);
}
