// codechi:test zut
use super::index_at_depth0::index_at_depth0;

// Fork frameworks/expo-router.ts:303-326.
#[test]
fn zut_comma_inside_brackets_is_skipped() {
    assert_eq!(index_at_depth0("f(a, b), c", b',', 0), Some(7));
}

// Fork frameworks/expo-router.ts:322.
#[test]
fn zut_optional_chaining_is_not_a_ternary() {
    assert_eq!(index_at_depth0("a?.b ?? c ? d : e", b'?', 0), Some(10));
}

// Fork frameworks/expo-router.ts:307-319.
#[test]
fn zut_delimiter_in_string_or_template_is_skipped() {
    assert_eq!(index_at_depth0("'é,' + `,`", b',', 0), None);
}
