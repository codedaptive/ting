// codechi:test zit
//! Recovery U2, bodiless declarations: the pinned extractStruct keeps a bodiless `record_declaration` (a record has no
//! body when it is positional) and drops any other bodiless struct unless the mapping allows it; the pinned extractClass
//! drops a bodiless class only when the mapping says a bodiless class is a forward declaration. The struct and class
//! skips are guards on covered behaviour; the record exemption is a RED case.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named};
use crate::tree_sitter::WalkerOptions;
use ::shared::Language;
use ::shared::NodeKind;

fn skip_bodiless_classes() -> WalkerOptions {
    WalkerOptions {
        skip_bodiless_class: true,
        ..WalkerOptions::default()
    }
}

// Guard, covered (tree-sitter.ts:2939-2940): a bodiless C struct is a forward declaration and mints nothing by default,
// while the same mapping mints a struct with a body, so the absence is the gate and not an unmapped type.
#[test]
fn recovery_u2_a_bodiless_c_struct_is_not_a_declaration() {
    let mut native = Native::new("c", Language::C);
    native.structs = &["struct_specifier"];
    let result = extract_checked("src/test.c", "struct S;\nstruct T { int a; };", &native);
    assert!(kinds_named(&result, "S").is_empty());
    assert_eq!(kinds_named(&result, "T"), [NodeKind::Struct]);
}

// Expected (tree-sitter.ts:2939-2940): the pinned extractStruct exempts a record_declaration from the bodiless gate, so a positional record struct
// without a body is still a struct.
#[test]
fn recovery_u2_a_bodiless_csharp_record_struct_is_still_a_struct() {
    let mut native = Native::new("csharp", Language::Csharp);
    native.structs = &["record_declaration"];
    let result = extract_checked("src/test.cs", "record struct R(int X);", &native);
    assert_eq!(kinds_named(&result, "R"), [NodeKind::Struct]);
}

// Guard, covered (tree-sitter.ts:2702-2704): a bodiless class is dropped when the mapping marks bodiless classes as
// forward declarations, and a class with a body under the same mapping is still a class.
#[test]
fn recovery_u2_a_bodiless_class_is_skipped_when_the_mapping_skips_them() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    native.walker_options = skip_bodiless_classes;
    let result = extract_checked("src/test.cpp", "class Foo;\nclass Bar {};", &native);
    assert!(kinds_named(&result, "Foo").is_empty());
    assert_eq!(kinds_named(&result, "Bar"), [NodeKind::Class]);
}

// Guard, covered (tree-sitter.ts:2702-2704): without the skip option a bodiless class is kept as a class.
#[test]
fn guard_recovery_u2_a_bodiless_class_is_kept_without_the_skip_option() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    let result = extract_checked("src/test.cpp", "class Foo;", &native);
    assert_eq!(kinds_named(&result, "Foo"), [NodeKind::Class]);
}
