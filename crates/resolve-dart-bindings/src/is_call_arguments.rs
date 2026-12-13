//! `is_call_arguments`: is a group a call's arguments in an initializer list?

use resolve_dart_lexer::Token;
use resolve_dart_lexer::token_before;

/// Whether the group after `head` is a call's arguments rather than a declaration's parameters (fork
/// `isCallArguments`, `dart-local-scope.ts:184-200`): a call in a constructor's initializer list (`: _value =
/// compute(x) {`, `: super.named(x) {`, `: assert(x) {`), never a named constructor `Foo.named(x)`.
pub(crate) fn is_call_arguments(code: &[u8], head: Token<'_>) -> bool {
    let Token::Word(word, at) = head else {
        return false;
    };
    if matches!(word, b"super" | b"this" | b"assert") {
        return true;
    }
    let Token::Char(before) = token_before(code, at) else {
        return false;
    };
    match code[before] {
        b'=' | b':' | b',' => true,
        b'.' => matches!(token_before(code, before), Token::Word(b"super" | b"this", _)),
        _ => false,
    }
}
