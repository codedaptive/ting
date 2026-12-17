// codechi:test zit
//! `is_call_arguments` tells an initializer-list call from a parameter list.

use super::is_call_arguments::is_call_arguments;
use super::token_before::token_before;

fn call_arguments(code: &str) -> bool {
    let bytes = code.as_bytes();
    is_call_arguments(bytes, token_before(bytes, code.find('(').unwrap()))
}

// Fork dart-local-scope.ts:189-198: `super(x)`, `_value = compute(x)`, `super.named(x)` are calls.
#[test]
fn zit_initializer_calls_are_call_arguments() {
    assert!(call_arguments(": super(x) {"));
    assert!(call_arguments(": _value = compute(x) {"));
    assert!(call_arguments(", assert(x) {"));
    assert!(call_arguments("  : super.named(x) {"));
}

// Fork dart-local-scope.ts:194-199: a named constructor and a function are declarations.
#[test]
fn zit_declarations_are_not() {
    assert!(!call_arguments("Foo.named(x) {"));
    assert!(!call_arguments("void f(x) {"));
    assert!(!call_arguments("(x) {"));
}
