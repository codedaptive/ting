// codechi:test zut
use super::utf16_prefix_lossy;

#[test]
fn zut_truncates_ascii_at_the_unit_limit() {
    assert_eq!(utf16_prefix_lossy("abcdef", 3), "abc");
}

#[test]
fn zut_counts_utf16_units_not_utf8_bytes() {
    assert_eq!(utf16_prefix_lossy("ééx", 2), "éé");
}

#[test]
fn zut_keeps_all_text_when_limit_exceeds_length() {
    assert_eq!(utf16_prefix_lossy("ab", 100), "ab");
}

#[test]
fn zut_replaces_a_split_surrogate_pair() {
    assert_eq!(utf16_prefix_lossy("a\u{1F600}b", 2), "a\u{FFFD}");
}

#[test]
fn zut_returns_empty_for_empty_input() {
    assert_eq!(utf16_prefix_lossy("", 5), "");
}

#[test]
fn zut_keeps_a_whole_surrogate_pair() {
    assert_eq!(utf16_prefix_lossy("a\u{1F600}b", 3), "a\u{1F600}");
}
