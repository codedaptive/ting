// codechi:test zit
//! Recovery U2, dispatch sweep: the pinned expression rungs reached by the declaration walk itself, outside any
//! function body (f2b04c92 tree-sitter.ts:1960-2015): a re-export's binding references, a Kotlin infix call (gated on
//! the language), a `new` and an anonymous class an instantiation opens in a field initializer.

use super::native_fixture::Native;
use super::observe::{all_refs, extract_checked, refs_from};
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::NodeKind;

// Guard (tree-sitter.ts:1960-1972, 5021-5039): a re-export links each source-side binding name from the file, never
// an alias and never `default`.
#[test]
fn guard_recovery_u2_a_re_export_links_each_source_side_binding_from_the_file() {
    let native = Native::new("typescript", Language::Typescript);
    let result = extract_checked("src/test.ts", "export { A, B as C, default as D } from './y';", &native);
    let imports = refs_from(&result, "test.ts", EdgeKind::Imports);
    assert_eq!(
        ["A", "B", "C", "D", "default"].map(|name| imports.contains(&name)),
        [true, true, false, false, false]
    );
}

// Guard (tree-sitter.ts:1960-1966): an export without a source is not a re-export, so it links no binding.
#[test]
fn guard_recovery_u2_an_export_without_a_source_links_no_binding() {
    let native = Native::new("typescript", Language::Typescript);
    let result = extract_checked("src/test.ts", "const A = 1; export { A };", &native);
    assert!(all_refs(&result, EdgeKind::Imports).is_empty());
}

// Guard (tree-sitter.ts:1995-1997, 5290-5306): a Kotlin infix call at file scope is a call from the file, named
// `receiver.fn` when the left operand is a plain name.
#[test]
fn guard_recovery_u2_a_file_scope_kotlin_infix_call_is_a_call_from_the_file() {
    let native = Native::new("kotlin", Language::Kotlin);
    let result = extract_checked("src/test.kt", "val r = x baz y\n", &native);
    assert_eq!(refs_from(&result, "test.kt", EdgeKind::Calls), ["x.baz"]);
}

// Guard (tree-sitter.ts:1995): the infix rung is Kotlin only, so a Scala infix expression is no call.
#[test]
fn guard_recovery_u2_a_scala_infix_expression_is_not_a_call() {
    let native = Native::new("scala", Language::Scala);
    let result = extract_checked("src/test.scala", "val r = x baz y\n", &native);
    assert!(all_refs(&result, EdgeKind::Calls).is_empty());
}

// Guard (tree-sitter.ts:2002-2003, 423-430): a file-scope `new` instantiates its class from the file.
#[test]
fn guard_recovery_u2_a_file_scope_new_instantiates_from_the_file() {
    let native = Native::new("javascript", Language::Javascript);
    let result = extract_checked("src/test.js", "new Foo();", &native);
    assert_eq!(refs_from(&result, "test.js", EdgeKind::Instantiates), ["Foo"]);
}

// Guard (tree-sitter.ts:2002-2015, 6999-7018): an anonymous class opened in an unmapped field's initializer is a
// class of its own beside the class that holds the field.
#[test]
fn guard_recovery_u2_an_anonymous_class_in_a_field_initializer_is_a_class() {
    let mut native = Native::new("java", Language::Java);
    native.classes = &["class_declaration"];
    native.methods = &["method_declaration"];
    let source = "class C { Runnable r = new Runnable() { public void run() {} }; }";
    let result = extract_checked("src/C.java", source, &native);
    let mut classes: Vec<&str> = result
        .nodes
        .iter()
        .filter(|n| n.kind == NodeKind::Class)
        .map(|n| n.name.as_str())
        .collect();
    classes.sort();
    assert_eq!(classes, ["<Runnable$anon@1>", "C"]);
}
