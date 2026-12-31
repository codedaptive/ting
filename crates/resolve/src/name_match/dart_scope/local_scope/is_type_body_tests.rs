// codechi:test zut
//! `is_type_body` tells a class, mixin, enum or extension body from a block.

use super::is_type_body::is_type_body;

fn opens_type_body(code: &str) -> bool {
    is_type_body(code.as_bytes(), code.len() - 1)
}

// Fork dart-local-scope.ts:380-386: class, extension and enum heads, modifiers and annotations allowed.
#[test]
fn zut_type_heads_open_type_bodies() {
    assert!(opens_type_body("class A {"));
    assert!(opens_type_body("extension E on A {"));
    assert!(opens_type_body("enum Color {"));
    assert!(opens_type_body("import 'x';\n@immutable\nsealed class A {"));
    assert!(opens_type_body("} abstract base mixin class M {"));
}

// Fork dart-local-scope.ts:380-386: a function body, or a word that only starts with `class`, is not one.
#[test]
fn zut_function_bodies_are_not() {
    assert!(!opens_type_body("void f() {"));
    assert!(!opens_type_body("classy() {"));
    assert!(!opens_type_body("{"));
}
