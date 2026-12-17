// codechi:test zit
//! Recovery U2, enums: the pinned extractEnum skips a bodiless enum; a Swift multi-case entry mints each case as its own
//! member; a Java enum constant with its own class body declares its members under the constant. The bodiless guard is
//! covered; the multi-case and entry-body cases are RED. Both fixture shapes were read from the pinned wasm grammars.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named, node_named};
use ::shared::Language;
use ::shared::NodeKind;

// Guard, covered (tree-sitter.ts:2988-2990): a bodiless enum is a type reference, not a definition, while the same
// mapping mints an enum with a body.
#[test]
fn recovery_u2_a_bodiless_enum_is_not_a_definition() {
    let mut native = Native::new("c", Language::C);
    native.enums = &["enum_specifier"];
    let result = extract_checked("src/test.c", "enum E;\nenum F { A };", &native);
    assert!(kinds_named(&result, "E").is_empty());
    assert_eq!(kinds_named(&result, "F"), [NodeKind::Enum]);
}

// Expected (tree-sitter.ts:3043-3058): the pinned Swift multi-case entry mints each case as its own member, so `case put, delete` gives both.
#[test]
fn recovery_u2_each_case_of_a_swift_multi_case_entry_is_a_member() {
    let mut native = Native::new("swift", Language::Swift);
    native.enums = &["class_declaration"];
    native.members = &["enum_entry"];
    let result = extract_checked("src/test.swift", "enum E { case put, delete }", &native);
    assert_eq!(kinds_named(&result, "put"), [NodeKind::EnumMember]);
    assert_eq!(kinds_named(&result, "delete"), [NodeKind::EnumMember]);
}

// Expected (tree-sitter.ts:3011-3024, 2259-2276): the pinned enum constant with its own class body declares its method under the constant, so the method is
// `E::PLUS::apply`.
#[test]
fn recovery_u2_a_java_enum_constant_body_method_is_owned_by_the_constant() {
    let mut native = Native::new("java", Language::Java);
    native.enums = &["enum_declaration"];
    native.members = &["enum_constant"];
    native.methods = &["method_declaration"];
    let result = extract_checked(
        "src/test.java",
        "enum E { PLUS { int apply() { return 1; } } }",
        &native,
    );
    assert_eq!(kinds_named(&result, "apply"), [NodeKind::Method]);
    assert_eq!(
        node_named(&result, "apply").map(|n| n.qualified_name.as_str()),
        Some("E::PLUS::apply")
    );
}
