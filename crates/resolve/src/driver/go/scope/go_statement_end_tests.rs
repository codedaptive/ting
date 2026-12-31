// codechi:test zut
use super::go_statement_end;

#[test]
fn ends_at_a_newline_or_semicolon_outside_brackets() {
    // Fork name-matcher.ts:3645-3654.
    assert_eq!(go_statement_end("a := f(x\n, y)\nb", 0), 13);
    assert_eq!(go_statement_end("x; y", 0), 1);
}

#[test]
fn ends_at_a_bracket_closing_an_outer_one() {
    assert_eq!(go_statement_end("a}", 0), 1);
}

#[test]
fn runs_to_the_end_without_a_terminator() {
    assert_eq!(go_statement_end("abc", 0), 3);
}
