//! `is_declaration_type`: does the token before a name make it a declaration?

use resolve_dart_blocks::Brackets;
use resolve_dart_lexer::is_dart_keyword;
use resolve_dart_lexer::is_word_char;
use resolve_dart_lexer::Token;
use resolve_dart_lexer::token_before;

/// Whether the token before a name followed by `=` / `;` makes it a declaration (fork `isDeclarationType`,
/// `dart-local-scope.ts:363-378`): `final` / `var` / `const`, a type (`Foo`, `Foo?`, `List<int>`, its type arguments
/// blanked) or a function type ending `Function(…)`.
pub(crate) fn is_declaration_type(code: &[u8], b: &Brackets, before: Token<'_>) -> bool {
    match before {
        Token::Word(word, _) => matches!(word, b"final" | b"var" | b"const") || !is_dart_keyword(word),
        Token::Char(at) if code[at] == b'?' => {
            at.checked_sub(1).is_some_and(|p| is_word_char(code[p]) || code[p] == b')')
        }
        Token::Char(at) if code[at] == b')' => b
            .index_at(at)
            .and_then(|k| b.partner[k])
            .is_some_and(|open| matches!(token_before(code, b.at[open]), Token::Word(b"Function", _))),
        Token::Char(_) | Token::Start => false,
    }
}
