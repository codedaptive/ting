// codechi:test zit
//! Recovery U2, dispatch sweep: the pinned C++ constructor prototype rung (f2b04c92 tree-sitter.ts:1585-1588) runs
//! before the declaration ladder. A `declaration` with no `type` field, directly in a class, struct or union body,
//! whose function declarator names the owner (languages/c-cpp.ts:2744-2750), is extracted as a method and its
//! subtree is not walked. Every other declaration takes the ladder. The mapping is the pinned cpp extractor's
//! (c-cpp.ts:2760-2789: `declarator` names a declaration) without its hooks.

use super::native_fixture::Native;
use super::observe::{all_refs, extract_checked, kinds_named};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

fn cpp_aggregates() -> Native {
    let mut native = Native::new("cpp", Language::Cpp);
    native.functions = &["function_definition"];
    native.methods = &["function_definition"];
    native.classes = &["class_specifier"];
    native.structs = &["struct_specifier"];
    native.unions = &["union_specifier"];
    native.variables = &["declaration"];
    native.name = "declarator";
    native
}

// Expected (tree-sitter.ts:1585-1588, c-cpp.ts:2744-2750): a class's constructor prototype, here with a default
// argument, is a method named by its declarator, beside the class it constructs.
#[test]
fn recovery_u2_a_cpp_class_constructor_prototype_with_a_default_is_a_method() {
    let result = extract_checked("src/test.cpp", "class C { C(int x = make()); };", &cpp_aggregates());
    assert_eq!(kinds_named(&result, "C"), [NodeKind::Class, NodeKind::Method]);
}

// Expected (tree-sitter.ts:1585-1588, c-cpp.ts:2746): a struct's constructor prototype is a method too.
#[test]
fn recovery_u2_a_cpp_struct_constructor_prototype_is_a_method() {
    let result = extract_checked("src/test.cpp", "struct S { S(); };", &cpp_aggregates());
    assert_eq!(kinds_named(&result, "S"), [NodeKind::Struct, NodeKind::Method]);
}

// Expected (tree-sitter.ts:1585-1588, c-cpp.ts:2746): a union's constructor prototype is a method too.
#[test]
fn recovery_u2_a_cpp_union_constructor_prototype_is_a_method() {
    let result = extract_checked("src/test.cpp", "union U { U(int a); };", &cpp_aggregates());
    assert_eq!(kinds_named(&result, "U"), [NodeKind::Union, NodeKind::Method]);
}

// Expected (tree-sitter.ts:1587, 2863-2869, 2414-2415): the rung returns without the children walk, and a bodiless
// method walks no parameter default, so the call in the default argument is recorded nowhere.
#[test]
fn recovery_u2_a_cpp_constructor_prototype_default_argument_is_not_walked() {
    let result = extract_checked("src/test.cpp", "class C { C(int x = make()); };", &cpp_aggregates());
    assert!(all_refs(&result, EdgeKind::Calls).is_empty());
}

// Guard (c-cpp.ts:2745): an ordinary member function prototype has a return type (a `field_declaration`, unmapped
// here), so it is not a constructor and mints no method.
#[test]
fn guard_recovery_u2_an_ordinary_member_function_prototype_is_not_a_constructor_method() {
    let result = extract_checked("src/test.cpp", "class C { void reset(int x = make()); };", &cpp_aggregates());
    assert!(kinds_named(&result, "reset").is_empty());
}

// Guard (c-cpp.ts:2745-2747): a file-scope prototype has a type and no class owner, so it is never a method.
#[test]
fn guard_recovery_u2_a_file_scope_cpp_prototype_is_not_a_method() {
    let result = extract_checked("src/test.cpp", "void reset(int x);", &cpp_aggregates());
    assert!(!kinds_named(&result, "reset").contains(&NodeKind::Method));
}

// Guard (c-cpp.ts:2748-2749): a bodiless declaration in a class whose declarator names something other than the
// class is not its constructor, so it mints no method.
#[test]
fn guard_recovery_u2_a_cpp_prototype_named_unlike_its_class_is_not_a_method() {
    let result = extract_checked("src/test.cpp", "class C { D(int a); };", &cpp_aggregates());
    assert!(kinds_named(&result, "D").is_empty());
}

// Guard (tree-sitter.ts:1668-1672, c-cpp.ts:2744): a constructor definition with a body is a `function_definition`,
// not a `declaration`; it is one method through the callable rung, never minted twice.
#[test]
fn guard_recovery_u2_a_cpp_constructor_definition_with_a_body_is_one_method() {
    let result = extract_checked("src/test.cpp", "class C { C() {} };", &cpp_aggregates());
    assert_eq!(kinds_named(&result, "C"), [NodeKind::Class, NodeKind::Method]);
}
