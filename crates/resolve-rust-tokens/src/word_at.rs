//! `word_at`: does a keyword start at an offset, a whole word?

use ::strip_comments_rust::is_ident_char;

/// Whether `word` starts at `i` of `code` with no identifier character on either side (the fork's `wordAt`).
pub fn word_at(code: &[u8], i: usize, word: &str) -> bool {
    let before = i.checked_sub(1).map(|j| code[j]);
    code.get(i..).is_some_and(|rest| rest.starts_with(word.as_bytes()))
        && !is_ident_char(before)
        && !is_ident_char(code.get(i + word.len()).copied())
}
