// codechi:test zit
//! Recovery U2, method sweep: a declaration the pinned walker cannot name. extractName falls back to `<anonymous>`
//! (f2b04c92 tree-sitter.ts:197-214), and createNode refuses only an empty name (2061-2063), so extractClass
//! (2694-2761), extractAggregate (2921-2982), extractEnum (2984-3041) and extractMethod (2763-2874) each mint a node
//! named `<anonymous>` and walk its body under it. Only extractFunction (2339-2351) and extractTypeAlias (4436) pass
//! an `<anonymous>` name over.

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named};
use ::shared::Language;
use ::shared::NodeKind;

fn c_types() -> Native {
    let mut native = Native::new("c", Language::C);
    native.structs = &["struct_specifier"];
    native.unions = &["union_specifier"];
    native.enums = &["enum_specifier"];
    native.members = &["enumerator"];
    native
}

// Expected (tree-sitter.ts:2921-2958, 197-214, 2061): an unnamed C struct with a body is a Struct named `<anonymous>`.
#[test]
fn recovery_u2_an_unnamed_c_struct_is_a_struct_named_anonymous() {
    let result = extract_checked("src/test.c", "struct { int a; };", &c_types());
    assert_eq!(kinds_named(&result, "<anonymous>"), [NodeKind::Struct]);
}

// Expected (tree-sitter.ts:2916-2958, 197-214, 2061): an unnamed C union with a body is a Union named `<anonymous>`.
#[test]
fn recovery_u2_an_unnamed_c_union_is_a_union_named_anonymous() {
    let result = extract_checked("src/test.c", "union { int a; };", &c_types());
    assert_eq!(kinds_named(&result, "<anonymous>"), [NodeKind::Union]);
}

// Expected (tree-sitter.ts:2984-3041, 3043-3049): an unnamed C enum is an Enum named `<anonymous>`, and its body is
// walked, so each enumerator is an enum member.
#[test]
fn recovery_u2_the_enumerators_of_an_unnamed_c_enum_are_members() {
    let result = extract_checked("src/test.c", "enum { A, B };", &c_types());
    assert_eq!(kinds_named(&result, "A"), [NodeKind::EnumMember]);
}

// Expected (tree-sitter.ts:2694-2761, 1668-1672): an unnamed C++ class is a Class named `<anonymous>` whose body is
// walked, so its member function is a method of it.
#[test]
fn recovery_u2_the_member_function_of_an_unnamed_cpp_class_is_a_method() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    native.functions = &["function_definition"];
    native.methods = &["function_definition"];
    native.name = "declarator";
    let result = extract_checked("src/test.cpp", "class { void m() {} };", &native);
    assert_eq!(kinds_named(&result, "m"), [NodeKind::Method]);
}

// Expected (tree-sitter.ts:2763-2835, 1716-1746): extractMethod has no `<anonymous>` rung, so a method-mapped member
// with no name inside a class (a TypeScript static block mapped as a method) is a Method named `<anonymous>`.
#[test]
fn recovery_u2_an_unnamed_method_inside_a_class_is_a_method_named_anonymous() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.classes = &["class_declaration"];
    native.methods = &["method_definition", "class_static_block"];
    let result = extract_checked("src/test.ts", "class C { static { f(); } }", &native);
    assert_eq!(kinds_named(&result, "<anonymous>"), [NodeKind::Method]);
}
