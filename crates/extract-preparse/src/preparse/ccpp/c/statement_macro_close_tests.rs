// codechi:test rit
use super::statement_macro_close;
use ::source_files::js::line_ranges;

fn close(source: &str) -> Option<(usize, usize)> {
    statement_macro_close(source.as_bytes(), &line_ranges(source.as_bytes()), 0, source.find('(').unwrap())
}

#[test]
fn finds_the_head_line_close_before_a_body_or_other_trailing_tokens() {
    assert_eq!(close("each(a) {"), Some((0, 6)));
    assert_eq!(close("each(({ x; })) trailing"), Some((0, 13)));
}

#[test]
fn skips_escaped_quotes_and_delimiters_in_a_head_line_literal() {
    assert_eq!(close("each(\"\\\"(}\",\n x)"), Some((1, 2)));
    assert_eq!(close("each('(',\n x)"), Some((1, 2)));
}

#[test]
fn skips_literals_in_continuations_before_testing_for_a_bail_token() {
    let source = "each(a,\n \"\\\";{})\", b)";
    assert_eq!(close(source), Some((1, source.lines().nth(1).unwrap().len() - 1)));
    assert_eq!(close("each(a,\n ')', b)"), Some((1, 7)));
}

#[test]
fn accepts_a_close_on_the_fifth_continuation_but_not_the_sixth() {
    assert_eq!(close("each(\n a,\n b,\n c,\n d,\n e)"), Some((5, 2)));
    assert_eq!(close("each(\n a,\n b,\n c,\n d,\n e,\n f)"), None);
}

#[test]
fn rejects_an_unbalanced_head_containing_any_semicolon() {
    assert_eq!(close("each(a;\n b)"), None);
    assert_eq!(close("each(\";\",\n b)"), None);
    assert_eq!(close("each(a;)"), Some((0, 7)));
}

#[test]
fn rejects_a_continuation_bail_token_only_before_the_close() {
    for token in [';', '{', '}'] {
        assert_eq!(close(&format!("each(a,\n {token} b)")), None);
        assert_eq!(close(&format!("each(a,\n b) {token}")), Some((1, 2)));
    }
}

#[test]
fn balances_nested_arguments_across_multiple_lines() {
    assert_eq!(close("each(inner(a,\n b),\n c) {"), Some((2, 2)));
    assert_eq!(close("each(a,\n \"unterminated )"), None);
}
