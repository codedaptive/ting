//! `starts_free`: the fork's `(?<![\w$.])`.

use resolve_dart_lexer::is_word_char;

/// Whether no identifier character or dot sits right before offset `at` of `code`, the fork's lookbehind
/// `(?<![\w$.])` (`dart-local-scope.ts:319`, `344`, `349`, `353`): a word starting there is not the tail of a longer
/// one, nor a member after a dot.
pub(crate) fn starts_free(code: &[u8], at: usize) -> bool {
    at.checked_sub(1).is_none_or(|p| !(is_word_char(code[p]) || code[p] == b'.'))
}
