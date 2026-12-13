//! `is_constructor_head`: is a group followed by `:` a constructor's parameter list?

use resolve_dart_lexer::is_dart_keyword;
use resolve_dart_lexer::Token;
use resolve_dart_lexer::token_before;

/// Whether the group after `head`, a `:` following it, is a constructor's parameter list (fork `isConstructorHead`,
/// `dart-local-scope.ts:202-220`): `Foo(this.x) :`, `const Foo.named(int x) :` at the start of a member, its type
/// capitalized (`_*[A-Z$]`); not a call in a conditional (`c ? f(x) : y`) nor a `case Foo(x):`.
pub fn is_constructor_head(code: &[u8], head: Token<'_>) -> bool {
    let Token::Word(word, at) = head else {
        return false;
    };
    if is_dart_keyword(word) {
        return false;
    }
    let (mut type_name, mut before) = (word, token_before(code, at));
    if let Token::Char(dot) = before {
        if code[dot] == b'.' {
            let Token::Word(owner, owner_at) = token_before(code, dot) else {
                return false;
            };
            type_name = owner;
            before = token_before(code, owner_at);
        }
    }
    if !type_name.iter().find(|&&c| c != b'_').is_some_and(|&c| c.is_ascii_uppercase() || c == b'$') {
        return false;
    }
    match before {
        Token::Word(word, _) => word == b"const" || word == b"external",
        Token::Char(at) => matches!(code[at], b';' | b'{' | b'}'),
        Token::Start => true,
    }
}
