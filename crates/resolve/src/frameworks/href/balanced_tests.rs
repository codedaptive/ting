// codechi:test zut
use super::balanced::balanced;

// Fork frameworks/expo-router.ts:516-530.
#[test]
fn zut_closed_brackets_and_strings_are_balanced() {
    assert!(balanced(" cond ? `/x?id=${id}` : '/é'"));
}

// Fork frameworks/expo-router.ts:526-529.
#[test]
fn zut_open_bracket_is_not_balanced() {
    assert!(!balanced(" f(a,"));
}

// Fork frameworks/expo-router.ts:520-523.
#[test]
fn zut_unclosed_string_is_not_balanced() {
    assert!(!balanced(" '/a"));
}
