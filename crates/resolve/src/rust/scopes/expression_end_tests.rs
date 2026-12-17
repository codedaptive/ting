// codechi:test zit
use super::expression_end::expression_end;
use super::pair_brackets::pair_brackets;

#[test]
fn an_expression_ends_at_a_top_level_comma_or_the_closing_bracket() {
    let code = "f(a, b) + x, y";
    assert_eq!(expression_end(code.as_bytes(), 0, &pair_brackets(code)), 11);
    let code = "(x + y)";
    assert_eq!(expression_end(code.as_bytes(), 1, &pair_brackets(code)), 6);
    let code = "g(x";
    assert_eq!(expression_end(code.as_bytes(), 0, &pair_brackets(code)), 3);
}
