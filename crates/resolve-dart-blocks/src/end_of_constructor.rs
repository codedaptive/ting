//! `end_of_constructor`: where a constructor's initializer list and body end.

use crate::brackets::Brackets;
use resolve_dart_lexer::Token;
use resolve_dart_lexer::token_before;

/// The end of a constructor's initializer list and body, from just past its `:` (fork `endOfConstructor`,
/// `dart-local-scope.ts:222-245`): the first `;` outside brackets, the close of the bracket around it, or the close of
/// the body: the first `{` that follows a word, `)`, `]` or a quote, where one after `=` (`: _m = {}`) starts a
/// value. The end of the code when none comes.
pub fn end_of_constructor(code: &[u8], b: &Brackets, from: usize) -> usize {
    let mut k = b.first_from(from);
    let mut pos = from;
    loop {
        let next = b.at.get(k).copied().unwrap_or(code.len());
        if let Some(semicolon) = code.get(pos..next).and_then(|span| span.iter().position(|&c| c == b';')) {
            return pos + semicolon;
        }
        if k >= b.at.len() {
            return code.len();
        }
        if matches!(code[next], b')' | b']' | b'}') {
            return next;
        }
        let Some(close) = b.partner[k] else {
            return code.len();
        };
        if code[next] == b'{' && opens_body(code, next) {
            return b.at[close];
        }
        pos = b.at[close] + 1;
        k = close + 1;
    }
}

/// Whether the `{` at `brace` follows a word, `)`, `]` or a quote: a body, not a value.
fn opens_body(code: &[u8], brace: usize) -> bool {
    match token_before(code, brace) {
        Token::Word(..) => true,
        Token::Char(at) => matches!(code[at], b')' | b']' | b'\'' | b'"'),
        Token::Start => false,
    }
}
