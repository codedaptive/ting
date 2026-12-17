// codechi:test zut
use super::match_paren::match_paren;

// Fork frameworks/expo-router.ts:173-197.
#[test]
fn zut_matches_nested_parens() {
    assert_eq!(match_paren("(a(b)c)d", 0), Some(6));
}

// Fork frameworks/expo-router.ts:177-185: a paren inside a string is text.
#[test]
fn zut_paren_in_string_is_skipped() {
    assert_eq!(match_paren("(')', \"(\")", 0), Some(9));
}

// Fork frameworks/expo-router.ts:196.
#[test]
fn zut_unbalanced_is_none() {
    assert_eq!(match_paren("(é", 0), None);
}
