// codechi:test zut
use super::python_constructor_call;

// Fork name-matcher.ts:1450-1476: a complete constructor expression names its class.
#[test]
fn zut_constructor_accepts_complete_calls() {
    for (text, expected) in [("Cls()", "Cls"), ("(Cls())", "Cls"), ("pkg.Cls(a, b)", "pkg.Cls")] {
        assert_eq!(python_constructor_call(text), Some(expected.to_string()));
    }
}

// Fork name-matcher.ts:1462-1472: trailing expressions and lowercase callees are not constructors.
#[test]
fn zut_constructor_rejects_partial_and_lowercase() {
    for text in ["Cls() if x else y", "make()", "Cls() + Other()", "Cls("] {
        assert_eq!(python_constructor_call(text), None, "{text}");
    }
}

// Fork name-matcher.ts:1464-1471: brackets in strings do not close the call, a trailing `\` continuation is
// allowed, and parentheses that wrap only part of the value are not peeled.
#[test]
fn zut_constructor_quoted_brackets_and_continuation() {
    assert_eq!(python_constructor_call("Cls(')', a)  \\"), Some("Cls".to_string()));
    assert_eq!(python_constructor_call("Cls(\n    a,\n)"), Some("Cls".to_string()));
    assert_eq!(python_constructor_call("(Cls()) + 1"), None);
}
