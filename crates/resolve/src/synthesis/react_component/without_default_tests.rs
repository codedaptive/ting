// codechi:test zut
use super::without_default::without_default;

// The fork's `item.replace(/\s*=(?![=>])[\s\S]*$/, '')`, 4fdda779 frameworks/react.ts:1907.

#[test]
fn default_and_its_blanks_are_cut() {
    assert_eq!(without_default("Page  =  Fallback"), "Page");
}

#[test]
fn item_without_default_is_kept() {
    assert_eq!(without_default("Page"), "Page");
}

#[test]
fn arrow_is_no_default() {
    assert_eq!(without_default("a => b"), "a => b");
}

#[test]
fn second_equals_of_a_comparison_starts_a_default() {
    // At `==` the first `=` is refused, the second (followed by a blank) matches.
    assert_eq!(without_default("a == b"), "a =");
}
