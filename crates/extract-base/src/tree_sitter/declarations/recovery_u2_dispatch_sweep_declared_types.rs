// codechi:test zit
//! Recovery U2, dispatch sweep: a type defined in a file-scope declaration's type (f2b04c92 tree-sitter.ts:1832-1834).
//! The pinned walker sets walkDeclaredTypes for C, and for C++ whose tree has no error (tree-sitter.ts:1019-1022), so
//! `struct Foo { … } foo = …;` defines `Foo` as if it were written on its own, and the variable keeps its node beside
//! it. A bodiless specifier is a type reference, not a definition (c-cpp.ts:47, isClassLikeDefinition).

use super::native_fixture::Native;
use super::observe::{extract_checked, kinds_named};
use ::shared::Language;
use ::shared::NodeKind;

fn c_declarations() -> Native {
    let mut native = Native::new("c", Language::C);
    native.structs = &["struct_specifier"];
    native.variables = &["declaration"];
    native.name = "declarator";
    native
}

// Expected (tree-sitter.ts:1019-1022, 1832-1834): in a C file the struct defined in a declaration's type is visited,
// so it is a Struct.
#[test]
fn recovery_u2_a_c_struct_defined_in_a_file_scope_declaration_is_a_struct() {
    let result = extract_checked("src/test.c", "struct Foo { int a; } foo = { 1 };", &c_declarations());
    assert_eq!(kinds_named(&result, "Foo"), [NodeKind::Struct]);
}

// Expected (tree-sitter.ts:1019-1022, 1832-1834): a C++ file whose tree has no error walks declared types too, so the
// class defined in a declaration's type is a Class.
#[test]
fn recovery_u2_a_cpp_class_defined_in_a_file_scope_declaration_is_a_class() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    native.variables = &["declaration"];
    native.name = "declarator";
    let result = extract_checked("src/test.cpp", "class K { int a; } k;", &native);
    assert_eq!(kinds_named(&result, "K"), [NodeKind::Class]);
}

// Guard (tree-sitter.ts:1835, 4245-4262): the variable a type-defining declaration declares keeps its own node.
#[test]
fn guard_recovery_u2_the_variable_of_a_type_defining_c_declaration_keeps_its_node() {
    let result = extract_checked("src/test.c", "struct Foo { int a; } foo = { 1 };", &c_declarations());
    assert_eq!(kinds_named(&result, "foo"), [NodeKind::Variable]);
}

// Guard (tree-sitter.ts:1833, c-cpp.ts:47): a bodiless struct in a declaration's type defines nothing.
#[test]
fn guard_recovery_u2_a_bodiless_struct_in_a_c_declaration_is_not_a_struct() {
    let result = extract_checked("src/test.c", "struct Foo foo;", &c_declarations());
    assert!(kinds_named(&result, "Foo").is_empty());
}
