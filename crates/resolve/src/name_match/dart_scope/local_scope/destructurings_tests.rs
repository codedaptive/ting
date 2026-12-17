// codechi:test zit
//! `destructurings` finds the destructuring declarations.

use super::destructurings::destructurings;
use super::match_brackets::match_brackets;

fn found(code: &[u8]) -> Vec<(usize, usize, usize)> {
    destructurings(code, &match_brackets(code))
}

// Fork dart-local-scope.ts:353-358: `final (a, b) = …` and `var Point(:x, :y) = …`.
#[test]
fn zit_destructuring_declarations() {
    assert_eq!(found(b"{ final (a, b) = pair; }"), [(2, 8, 13)]);
    assert_eq!(found(b"var Point(:x, :y) = p;"), [(0, 9, 16)]);
}

// Fork dart-local-scope.ts:358: `==`, or an `=` past three characters after the close, is no declaration.
#[test]
fn zit_comparison_or_distant_equals_is_not() {
    assert!(found(b"final (a, b) == c").is_empty());
    assert!(found(b"final (a)   = 1").is_empty());
}

// Fork dart-local-scope.ts:353: a keyword inside a longer word is none.
#[test]
fn zit_keyword_inside_a_word_is_not() {
    assert!(found(b"xfinal (a) = 1").is_empty());
}
