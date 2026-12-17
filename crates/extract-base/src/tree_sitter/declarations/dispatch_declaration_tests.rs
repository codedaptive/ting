// codechi:test rit
//! `dispatch_declaration`: the main visitor's declaration ladder in source priority (f2b04c92 tree-sitter.ts:
//! 1579-2034): the C/C++ rungs before the ladder, the member and Swift property rungs, and the expression rungs.
//! Fixtures parse cleanly as their own grammar.

use crate::tree_sitter::members_types::native_fixture::Native;
use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::LanguageExtractor;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

fn extract(path: &str, source: &str, native: &Native) -> ExtractionResult {
    let mut parser = ::tree_sitter::Parser::new();
    parser.set_language(&native.grammar()).expect("grammar");
    assert!(!parser.parse(source, None).expect("tree").root_node().has_error(), "fixture parse: {source}");
    extract_tree_sitter(path, source, native)
}

fn kinds(result: &ExtractionResult, name: &str) -> Vec<NodeKind> {
    result.nodes.iter().filter(|n| n.name == name).map(|n| n.kind).collect()
}

fn refs_from<'a>(result: &'a ExtractionResult, owner: &str, kind: EdgeKind) -> Vec<&'a str> {
    let ids: Vec<&str> = result.nodes.iter().filter(|n| n.name == owner).map(|n| n.id.as_str()).collect();
    result
        .unresolved_references
        .iter()
        .filter(|r| ids.contains(&r.from_node_id.as_str()) && r.reference_kind == ReferenceKind::Edge(kind))
        .map(|r| r.reference_name.as_str())
        .collect()
}

// tree-sitter.ts:1585-1588: a C++ constructor prototype is a method before any ladder rung, even with `declaration`
// mapped as a variable type.
#[test]
fn a_cpp_constructor_prototype_is_a_method_ahead_of_the_ladder() {
    let mut native = Native::new("cpp", Language::Cpp);
    native.classes = &["class_specifier"];
    native.variables = &["declaration"];
    native.name = "declarator";
    let result = extract("src/a.cpp", "class C { C(int x); };", &native);
    assert_eq!(kinds(&result, "C"), [NodeKind::Class, NodeKind::Method]);
}

// tree-sitter.ts:1596-1604: a C function-like macro is a constant signed by its trimmed directive.
#[test]
fn a_c_function_like_macro_is_a_constant_signed_by_its_directive() {
    let result = extract("src/a.c", "#define TRACE(x) log(x)\n", &Native::new("c", Language::C));
    let traced: Vec<_> =
        result.nodes.iter().filter(|n| n.name == "TRACE").map(|n| (n.kind, n.signature.as_deref())).collect();
    assert_eq!(traced, [(NodeKind::Constant, Some("#define TRACE(x) log(x)"))]);
}

// tree-sitter.ts:1777-1797: a property type inside a class is a property.
#[test]
fn a_property_type_inside_a_class_is_a_property() {
    let mut native = Native::new("typescript", Language::Typescript);
    native.classes = &["class_declaration"];
    native.properties = &["public_field_definition"];
    let result = extract("src/a.ts", "class A { p: string = \"\"; }", &native);
    assert_eq!(kinds(&result, "p"), [NodeKind::Property]);
}

// tree-sitter.ts:1799-1806: a field type inside a struct is a field.
#[test]
fn a_field_type_inside_a_struct_is_a_field() {
    let mut native = Native::new("rust", Language::Rust);
    native.structs = &["struct_item"];
    native.fields = &["field_declaration"];
    let result = extract("src/a.rs", "struct S { a: u8 }", &native);
    assert_eq!(kinds(&result, "a"), [NodeKind::Field]);
}

// tree-sitter.ts:1777, 1799: the property rung comes before the field rung.
#[test]
fn the_property_rung_precedes_the_field_rung() {
    let mut native = Native::new("rust", Language::Rust);
    native.structs = &["struct_item"];
    native.properties = &["field_declaration"];
    native.fields = &["field_declaration"];
    let result = extract("src/a.rs", "struct S { a: u8 }", &native);
    assert_eq!(kinds(&result, "a"), [NodeKind::Property]);
}

// tree-sitter.ts:1859-1863: a Swift property is a member only inside a type; at file scope, with no variable type
// mapped, it is nothing.
#[test]
fn a_swift_property_is_a_member_only_inside_a_type() {
    let mut native = Native::new("swift", Language::Swift);
    native.classes = &["class_declaration"];
    let result = extract("src/A.swift", "var top = 1\nclass A {\n    var inner = 2\n}\n", &native);
    assert_eq!((kinds(&result, "top"), kinds(&result, "inner")), (vec![], vec![NodeKind::Field]));
}

// tree-sitter.ts:1959-1971: a TS re-export imports what it names from the file.
#[test]
fn a_re_export_imports_its_bindings_from_the_file() {
    let result = extract("src/test.ts", "export { A } from './y';", &Native::new("typescript", Language::Typescript));
    assert!(refs_from(&result, "test.ts", EdgeKind::Imports).contains(&"A"));
}

// tree-sitter.ts:1995-1997: a Kotlin infix expression is a call; the rung is Kotlin only, so Scala's is not.
#[test]
fn a_kotlin_infix_expression_is_a_call_and_a_scala_one_is_not() {
    let kotlin = extract("src/a.kt", "val r = x baz y\n", &Native::new("kotlin", Language::Kotlin));
    let scala = extract("src/a.scala", "val r = x baz y\n", &Native::new("scala", Language::Scala));
    assert_eq!(
        (refs_from(&kotlin, "a.kt", EdgeKind::Calls), refs_from(&scala, "a.scala", EdgeKind::Calls)),
        (vec!["x.baz"], vec![])
    );
}

// tree-sitter.ts:2002-2003: a `new` at file scope instantiates its class from the file.
#[test]
fn a_new_expression_instantiates_from_the_file() {
    let result = extract("src/a.js", "new Foo();", &Native::new("javascript", Language::Javascript));
    assert_eq!(refs_from(&result, "a.js", EdgeKind::Instantiates), ["Foo"]);
}
