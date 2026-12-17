// codechi:test zut
use super::opens_call::opens_call;

/// Fork name-matcher.ts:4567: `\s*(?:\?\.\s*)?[(<]` at the start of the text.
#[test]
fn call_openers_match() {
    for rest in ["(x)", "  (x)", "<T>(x)", "?.(x)", " ?. (x)", "\t<"] {
        assert!(opens_call(rest), "{rest:?}");
    }
}

/// Fork name-matcher.ts:4567: anything else after the name is not a call.
#[test]
fn other_text_does_not_match() {
    for rest in ["", " = 1", ".x()", "!()", "?.x()", "x(", ") ("] {
        assert!(!opens_call(rest), "{rest:?}");
    }
}
