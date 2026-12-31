// codechi:test zut
//! `is_dart_keyword` knows the reserved, built-in and contextual words.

use super::dart_keywords::is_dart_keyword;

// Fork dart-local-scope.ts:457-462: the reserved words and the built-in ones.
#[test]
fn zit_reserved_and_built_in_words_are_keywords() {
    for word in ["class", "late", "required", "factory", "when", "yield"] {
        assert!(is_dart_keyword(word.as_bytes()), "{word}");
    }
}

// Fork dart-local-scope.ts:457-462: a name, even `Function`, is not.
#[test]
fn zit_names_are_not() {
    for word in ["create", "Function", "emit"] {
        assert!(!is_dart_keyword(word.as_bytes()), "{word}");
    }
}
