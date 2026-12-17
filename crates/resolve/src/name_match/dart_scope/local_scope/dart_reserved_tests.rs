// codechi:test zut
//! `is_dart_reserved` knows Dart's reserved words.

use super::dart_reserved::is_dart_reserved;

// Fork dart-local-scope.ts:445-449.
#[test]
fn zut_reserved_words_are_reserved() {
    for word in ["assert", "class", "this", "var", "with", "null"] {
        assert!(is_dart_reserved(word.as_bytes()), "{word}");
    }
}

// Fork dart-local-scope.ts:445-449,457-462: built-in words and names are not reserved.
#[test]
fn zut_built_ins_and_names_are_not() {
    for word in ["late", "required", "create", "Class"] {
        assert!(!is_dart_reserved(word.as_bytes()), "{word}");
    }
}
