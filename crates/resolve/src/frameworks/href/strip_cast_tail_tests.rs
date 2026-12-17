// codechi:test zut
use super::strip_cast_tail::strip_cast_tail;

// Fork frameworks/expo-router.ts:371,465.
#[test]
fn zut_as_cast_is_removed() {
    assert_eq!(strip_cast_tail("href as Href<string>"), "href");
}

// Fork frameworks/expo-router.ts:371,465.
#[test]
fn zut_satisfies_is_removed() {
    assert_eq!(strip_cast_tail("'/x' satisfies Href"), "'/x'");
}

// Fork frameworks/expo-router.ts:465: `as` inside a word is not a cast.
#[test]
fn zut_expression_without_cast_is_unchanged() {
    assert_eq!(strip_cast_tail("'/canvas'"), "'/canvas'");
}
