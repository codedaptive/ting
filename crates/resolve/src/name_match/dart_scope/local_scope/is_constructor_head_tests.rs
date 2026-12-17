// codechi:test zit
//! `is_constructor_head` tells a constructor's parameter list from a call before `:`.

use super::is_constructor_head::is_constructor_head;
use super::token_before::token_before;

fn constructor_head(code: &str) -> bool {
    let bytes = code.as_bytes();
    is_constructor_head(bytes, token_before(bytes, code.rfind('(').unwrap()))
}

// Fork dart-local-scope.ts:207-220: a capitalized type at a member's start, maybe named, maybe `const`.
#[test]
fn zit_constructors_are_heads() {
    assert!(constructor_head("  A(this.x) :"));
    assert!(constructor_head("const Foo.named(int x) :"));
    assert!(constructor_head("{ _Foo(x) :"));
}

// Fork dart-local-scope.ts:205,217-219: a call in a conditional, a `case` pattern, a lower-case name are not.
#[test]
fn zit_calls_and_patterns_are_not() {
    assert!(!constructor_head("c ? f(x) :"));
    assert!(!constructor_head("case Foo(x):"));
    assert!(!constructor_head("x = Foo(x) :"));
}
