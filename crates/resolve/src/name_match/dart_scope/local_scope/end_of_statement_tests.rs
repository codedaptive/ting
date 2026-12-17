// codechi:test zit
//! `end_of_statement` finds where an expression or statement ends.

use super::end_of_statement::end_of_statement;
use super::match_brackets::match_brackets;

// Fork dart-local-scope.ts:405-421: a statement ends at its `;`, an expression at its first `,`, the brackets it opens
// skipped.
#[test]
fn zit_statement_and_expression_ends() {
    let code = b"a = f(1, 2), b; c";
    let b = match_brackets(code);
    assert_eq!(end_of_statement(code, &b, 0, false), 14);
    assert_eq!(end_of_statement(code, &b, 0, true), 11);
}

// Fork dart-local-scope.ts:415: a `=> …` body in an argument list ends at the bracket around it.
#[test]
fn zit_ends_at_the_close_around_it() {
    let code = b"g(x => y)";
    assert_eq!(end_of_statement(code, &match_brackets(code), 6, true), 8);
}

// Fork dart-local-scope.ts:413: no end in sight: the end of the code.
#[test]
fn zit_ends_with_the_code() {
    let code = b"a b";
    assert_eq!(end_of_statement(code, &match_brackets(code), 0, false), 3);
}
