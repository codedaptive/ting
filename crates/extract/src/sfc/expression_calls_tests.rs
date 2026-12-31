// codechi:test zut
use super::expression_calls;

#[test]
fn names_each_callee_with_its_offset() {
    let got = expression_calls(b"cn('a', buttonVariants({ x })) + obj.method (1)");
    assert_eq!(got, [("cn".into(), 0), ("buttonVariants".into(), 8), ("obj.method".into(), 33)]);
}

#[test]
fn a_dollar_name_after_punctuation_starts_at_its_word() {
    assert_eq!(expression_calls(b"$state(0)"), [("state".to_string(), 1)]);
    assert_eq!(expression_calls(b"a.$b()"), [("a.$b".to_string(), 0)]);
    assert!(expression_calls(b"x + y").is_empty());
}
