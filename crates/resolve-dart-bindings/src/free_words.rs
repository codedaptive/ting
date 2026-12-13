//! `free_words`: the identifiers of the code that stand on their own.

use crate::is_ident_start::is_ident_start;
use resolve_dart_lexer::is_word_char;
use crate::starts_free::starts_free;

/// The start and end of every identifier `[A-Za-z_$][\w$]*` of `code`, whole, that no identifier character or dot
/// comes right before: the fork's `(?<![\w$.])([A-Za-z_$][\w$]*)` (`dart-local-scope.ts:319`, `344`) where a
/// lookahead `(?![\w$])` or one past blanks makes the identifier whole.
pub(crate) fn free_words(code: &[u8]) -> Vec<(usize, usize)> {
    let mut words = Vec::new();
    let mut i = 0;
    while i < code.len() {
        if !is_ident_start(code[i]) || !starts_free(code, i) {
            i += 1;
            continue;
        }
        let end = i + code[i..].iter().take_while(|&&c| is_word_char(c)).count();
        words.push((i, end));
        i = end;
    }
    words
}
