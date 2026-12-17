// codechi:test zut
use super::skip_string::skip_string;

// 4fdda779 frameworks/object-literal.ts:39-56: the closing quote, escapes stepped over, a template's `${…}` matched.

#[test]
fn zut_escaped_quote_does_not_close() {
    assert_eq!(skip_string("'a\\'b' x", 0), Some(5));
}

#[test]
fn zut_other_quote_does_not_close() {
    assert_eq!(skip_string("\"a'b\"", 0), Some(4));
}

#[test]
fn zut_template_interpolation_holding_a_backtick() {
    assert_eq!(skip_string("`a${'`'}b`", 0), Some(9));
}

#[test]
fn zut_unclosed_is_none() {
    assert_eq!(skip_string("'abc", 0), None);
}
