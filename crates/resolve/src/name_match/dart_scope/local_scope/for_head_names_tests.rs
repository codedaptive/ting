// codechi:test zut
//! `for_head_names` reads the variables a `for` head declares.

use super::for_head_names::for_head_names;

fn names(head: &str) -> Vec<&str> {
    for_head_names(head.as_bytes()).into_iter().map(|n| std::str::from_utf8(n).unwrap()).collect()
}

// Fork dart-local-scope.ts:303-309: a for-in loop's variable, typed, untyped or a pattern.
#[test]
fn zit_for_in_variables() {
    assert_eq!(names("final x in xs"), ["x"]);
    assert_eq!(names("Foo? item in items"), ["item"]);
    assert_eq!(names("var (a, b) in pairs"), ["a", "b"]);
}

// Fork dart-local-scope.ts:311-313: a C-style loop's declared variables.
#[test]
fn zit_c_style_declarations() {
    assert_eq!(names("var i = 0, j = n; i < j; i++"), ["i", "j"]);
    assert_eq!(names("int i = 0; i < n; i++"), ["i"]);
}

// Fork dart-local-scope.ts:312: an initializer that declares nothing binds nothing.
#[test]
fn zit_plain_assignment_declares_nothing() {
    assert!(names("i = 0; i < n; i++").is_empty());
}
