// codechi:test zit
//! `token_before` reads the word or character before an offset.

use super::token::Token;
use super::token_before::token_before;

// Fork dart-local-scope.ts:423-431: the word before, blanks skipped.
#[test]
fn zit_word_before_offset() {
    let code = b"int  value =";
    assert_eq!(token_before(code, 11), Token::Word(b"value", 5));
    assert_eq!(token_before(code, 5), Token::Word(b"int", 0));
}

// Fork dart-local-scope.ts:429: no word there: the character's offset.
#[test]
fn zit_character_before_offset() {
    assert_eq!(token_before(b"f(x) {", 5), Token::Char(3));
}

// Fork dart-local-scope.ts:429: only blanks before: the start (`at: -1`).
#[test]
fn zit_start_of_code() {
    assert_eq!(token_before(b"  x", 2), Token::Start);
}
