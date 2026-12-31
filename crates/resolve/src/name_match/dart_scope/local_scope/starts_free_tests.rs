// codechi:test zut
//! `starts_free` is the fork's `(?<![\w$.])`.

use super::starts_free::starts_free;

// Fork dart-local-scope.ts:319,344: a word at the start or after a blank stands free.
#[test]
fn zut_start_and_after_blank_are_free() {
    let code = b"a.b c$d";
    assert!(starts_free(code, 0));
    assert!(starts_free(code, 4));
}

// Fork dart-local-scope.ts:319,344: after a dot (a member) or a `$` (the same word) it does not.
#[test]
fn zut_after_dot_or_word_character_is_not_free() {
    let code = b"a.b c$d";
    assert!(!starts_free(code, 2));
    assert!(!starts_free(code, 6));
}
