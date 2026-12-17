// codechi:test zit
//! Recovery U2, dispatch sweep: the class-like gate of the pinned property and field rungs (f2b04c92
//! tree-sitter.ts:1778, 1799). A mapped property or field outside a class-like owner is not a member, so it mints
//! nothing; recovery_u2_controls_lists.rs asserts the same mappings inside an owner.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named};
use ::shared::Language;

// Guard (tree-sitter.ts:1778): a TS property signature in an object type literal, outside any type, is no property.
#[test]
fn guard_recovery_u2_a_property_type_outside_a_class_like_owner_is_not_a_property() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.properties = &["property_signature"];
    let result = extract_checked("src/test.ts", "type T = { p: string };", &native);
    assert!(kinds_named(&result, "p").is_empty());
}

// Guard (tree-sitter.ts:1799): a Rust struct field whose struct is unmapped has no class-like owner, so it is no field.
#[test]
fn guard_recovery_u2_a_field_type_outside_a_class_like_owner_is_not_a_field() {
    let mut native = Native::new("rust", Language::Rust);
    native.fields = &["field_declaration"];
    let result = extract_checked("src/test.rs", "struct S { a: u8 }", &native);
    assert!(kinds_named(&result, "a").is_empty());
}
