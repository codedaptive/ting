// codechi:test zut
//! Specifier list from fork 4fdda779: src/extraction/languages/c-cpp.ts:47.

use super::C_CLASS_LIKE_SPECIFIERS;

#[test]
fn u1_review_sibling_class_like_specifiers_match_fork() {
    assert_eq!(
        C_CLASS_LIKE_SPECIFIERS,
        ["class_specifier", "struct_specifier", "union_specifier", "enum_specifier"]
    );
}
