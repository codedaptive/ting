//! `token_before`: the word or character right before an offset.

use crate::is_space::is_space;
use crate::is_word_char::is_word_char;
use crate::token::Token;

/// The word right before offset `at` of `code`, whitespace skipped; else the character there; else the start (fork
/// `tokenBefore`, `dart-local-scope.ts:423-431`).
pub fn token_before(code: &[u8], at: usize) -> Token<'_> {
    let Some(last) = code[..at].iter().rposition(|&b| !is_space(b)) else {
        return Token::Start;
    };
    let start = code[..=last].iter().rposition(|&b| !is_word_char(b)).map_or(0, |p| p + 1);
    if start > last {
        return Token::Char(last);
    }
    Token::Word(&code[start..=last], start)
}
