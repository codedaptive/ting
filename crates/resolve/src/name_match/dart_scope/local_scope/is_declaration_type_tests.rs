// codechi:test zit
//! `is_declaration_type` tells a declaration's type from other tokens.

use super::is_declaration_type::is_declaration_type;
use super::match_brackets::match_brackets;
use super::token_before::token_before;

/// Whether the last character of `code`, a name, is declared by what precedes it.
fn declares(code: &str) -> bool {
    let bytes = code.as_bytes();
    is_declaration_type(bytes, &match_brackets(bytes), token_before(bytes, bytes.len() - 1))
}

// Fork dart-local-scope.ts:368-376: `final`, a type, a nullable type, a function type.
#[test]
fn zit_keywords_and_types_declare() {
    assert!(declares("final x"));
    assert!(declares("Foo x"));
    assert!(declares("Foo? x"));
    assert!(declares("void Function() x"));
}

// Fork dart-local-scope.ts:369-377: a keyword, a conditional's `?`, a call, an operator do not.
#[test]
fn zit_other_tokens_do_not() {
    assert!(!declares("return x"));
    assert!(!declares("c ? x"));
    assert!(!declares("f() x"));
    assert!(!declares("= x"));
}
