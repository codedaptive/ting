// codechi:test zut
use super::python_conditional_arms;

// Fork name-matcher.ts:27974-27994.
#[test]
fn zut_conditional_arms_at_top_level() {
    assert_eq!(python_conditional_arms("A() if t else B()"), Some(("A()".into(), "B()".into())));
}

#[test]
fn zut_conditional_arms_ignore_nested_and_string_keywords() {
    assert_eq!(python_conditional_arms("f(A if t else B)"), None);
    assert_eq!(python_conditional_arms("'A if t else B'"), None);
    assert_eq!(python_conditional_arms("A if t"), None);
}
