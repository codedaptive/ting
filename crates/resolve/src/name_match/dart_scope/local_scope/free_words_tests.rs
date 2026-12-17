// codechi:test zut
//! `free_words` finds the identifiers that stand on their own.

use super::free_words::free_words;

// Fork dart-local-scope.ts:319,344: a member after a dot, or a word after a digit, is not free; `$` is part of a word.
#[test]
fn zit_free_identifiers_whole() {
    assert_eq!(free_words(b"a.b c$d 9x _y"), [(0, 1), (4, 7), (11, 13)]);
}

// Fork dart-local-scope.ts:319,344: no identifier, no words.
#[test]
fn zit_punctuation_only_has_none() {
    assert!(free_words(b"(), 12 ;").is_empty());
}
