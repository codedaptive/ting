// codechi:test zit
//! `is_cpp_constructor_declaration`: a C++ constructor prototype directly in its class, struct or union body
//! (f2b04c92 languages/c-cpp.ts:2743-2751), read on the C++ grammar's own parse.

use super::is_cpp_constructor_declaration;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

fn first_of_kind(kind: &str, source: &str) -> bool {
    let mut verdict = None;
    with_syntax("cpp", source, |root| {
        let node = find(root, kind).expect("fixture node");
        verdict = Some(is_cpp_constructor_declaration(node, &WalkSource::utf8(source)));
    });
    verdict.expect("verdict")
}

// c-cpp.ts:2744-2750: an untyped prototype in a class body whose declarator names the class.
#[test]
fn a_class_constructor_prototype_is_a_constructor() {
    assert!(first_of_kind("declaration", "class C { C(int x = 1); };"));
}

// c-cpp.ts:2746: a struct owns constructors too.
#[test]
fn a_struct_constructor_prototype_is_a_constructor() {
    assert!(first_of_kind("declaration", "struct S { S(); };"));
}

// c-cpp.ts:2746: a union owns constructors too.
#[test]
fn a_union_constructor_prototype_is_a_constructor() {
    assert!(first_of_kind("declaration", "union U { U(int a); };"));
}

// c-cpp.ts:2748-2749: a prototype naming something other than its owner is not its constructor.
#[test]
fn a_prototype_named_unlike_its_owner_is_not_a_constructor() {
    assert!(!first_of_kind("declaration", "class C { D(int a); };"));
}

// c-cpp.ts:2748-2749: a destructor's declarator is `~C`, which is not the owner's name.
#[test]
fn a_destructor_prototype_is_not_a_constructor() {
    assert!(!first_of_kind("declaration", "class C { ~C(); };"));
}

// c-cpp.ts:2744: a member prototype with a return type is a `field_declaration`, never this shape.
#[test]
fn a_typed_member_prototype_is_not_a_constructor() {
    assert!(!first_of_kind("field_declaration", "class C { void reset(); };"));
}

// c-cpp.ts:2744-2746: a file-scope prototype has a type and no owning body.
#[test]
fn a_file_scope_prototype_is_not_a_constructor() {
    assert!(!first_of_kind("declaration", "void reset(int x);"));
}
