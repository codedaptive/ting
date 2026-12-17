// codechi:test zut
//! Fork `pastExpression` cases.
use super::past_expression::past_expression;

#[test]
fn consumes_await_generic_calls_and_members() {
    let s = b"await Html.Partial<Row>(\"x\").Name;";
    assert_eq!(past_expression(s, 0), s.len() - 1);
    let s = b"Model.Items[0]?.Name;";
    assert_eq!(past_expression(s, 0), s.len() - 1);
}
#[test]
fn stops_at_unclosed_call_or_invalid_name() {
    assert_eq!(past_expression(b"Foo(open", 0), 3);
    assert_eq!(past_expression(b"123", 0), 0);
}
#[test]
fn initial_name_window_is_128_units() {
    let s = vec![b'a'; 140];
    assert_eq!(past_expression(&s, 0), 128);
}
