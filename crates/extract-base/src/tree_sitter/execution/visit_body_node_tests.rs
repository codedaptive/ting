// codechi:test rit
//! Sibling tests for `visit_body_node` (f2b04c92 tree-sitter.ts:7464-7745, visitForCallsAndStructure 7466), observed
//! through native extractions of function bodies.

use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::members_types::native_fixture::Native;
use ::shared::EdgeKind;
use ::shared::ExtractionResult;
use ::shared::Language;
use ::shared::NodeKind;
use ::shared::ReferenceKind;

/// The calls emitted from the single node named `owner`, in order.
fn calls_from(result: &ExtractionResult, owner: &str) -> Vec<String> {
    let owners: Vec<&str> = result.nodes.iter().filter(|n| n.name == owner).map(|n| n.id.as_str()).collect();
    assert_eq!(owners.len(), 1, "{owner} is extracted once: {:?}", result.nodes);
    result
        .unresolved_references
        .iter()
        .filter(|r| r.from_node_id == owners[0] && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.clone())
        .collect()
}

fn rust(source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_item"],
        structs: &["struct_item"],
        ..Native::bound("rust", Language::Rust)
    };
    extract_tree_sitter("src/test.rs", source, &native)
}

fn c_family(grammar_id: &'static str, language: Language, path: &str, source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_definition"],
        name: "declarator",
        ..Native::bound(grammar_id, language)
    };
    extract_tree_sitter(path, source, &native)
}

fn typescript(source: &str) -> ExtractionResult {
    let native = Native {
        functions: &["function_declaration", "arrow_function", "function_expression"],
        ..Native::bound("typescript", Language::Typescript)
    };
    extract_tree_sitter("src/test.ts", source, &native)
}

// tree-sitter.ts:7736-7741: every named child is walked, so a call inside a nested block is the function's.
#[test]
fn a_call_in_a_nested_block_belongs_to_the_function() {
    let result = rust("fn f(c: bool) { if c { g(); } }");
    assert_eq!(calls_from(&result, "f"), ["g"]);
}

// tree-sitter.ts:7491-7493, 7736-7741: a call is linked before the walk descends into its arguments.
#[test]
fn a_call_is_linked_before_the_calls_in_its_arguments() {
    let result = rust("fn f() { a(b()); }");
    assert_eq!(calls_from(&result, "f"), ["a", "b"]);
}

// tree-sitter.ts:7672-7676: a named function in a body is its own node and owns the calls in its body.
#[test]
fn a_named_nested_function_owns_its_calls() {
    let result = rust("fn outer() { fn inner() { h(); } k(); }");
    assert_eq!(calls_from(&result, "outer"), ["k"]);
    assert_eq!(calls_from(&result, "inner"), ["h"]);
}

// tree-sitter.ts:7718-7721: a struct declared in a body is extracted as a structure and the walk goes on after it.
// The struct has a body: extractAggregate (2938-2941) skips a bodiless `struct S;` unless the language allows it.
#[test]
fn a_struct_in_a_body_is_extracted_as_a_structure() {
    let result = rust("fn f() { struct S { x: u8 } g(); }");
    let kinds: Vec<NodeKind> = result.nodes.iter().filter(|n| n.name == "S").map(|n| n.kind).collect();
    assert_eq!(kinds, [NodeKind::Struct]);
    assert_eq!(calls_from(&result, "f"), ["g"]);
}

// tree-sitter.ts:7470-7473 (#1838): a C function-like macro defined in a body is still a macro.
#[test]
fn a_c_function_like_macro_in_a_body_is_still_a_macro() {
    let source = "void f(void) {\n#define SQ(x) ((x) * (x))\n  g();\n}\n";
    let result = c_family("c", Language::C, "src/test.c", source);
    let kinds: Vec<NodeKind> = result.nodes.iter().filter(|n| n.name == "SQ").map(|n| n.kind).collect();
    assert_eq!(kinds, [NodeKind::Constant]);
    assert_eq!(calls_from(&result, "f"), ["g"]);
}

// tree-sitter.ts:7573-7594: function-pointer bindings are recorded for C++ only; C keeps the local's own name.
#[test]
fn function_pointer_bindings_are_recorded_for_cpp_only() {
    let source = "void f() { k = &kern; k(); }";
    let cpp = c_family("cpp", Language::Cpp, "src/test.cpp", source);
    assert_eq!(calls_from(&cpp, "f"), ["kern"]);
    let c = c_family("c", Language::C, "src/test.c", source);
    assert_eq!(calls_from(&c, "f"), ["k"]);
}

// tree-sitter.ts:7678-7681: an arrow a React handler hook binds is a function named by the declarator, owning its
// calls; the hook call stays with the enclosing function.
#[test]
fn a_hook_bound_arrow_is_a_function_named_by_its_declarator() {
    let result = typescript("function C() { const onClick = useCallback(() => { save(); }, []); }");
    assert_eq!(calls_from(&result, "C"), ["useCallback"]);
    assert_eq!(calls_from(&result, "onClick"), ["save"]);
}

// tree-sitter.ts:7670-7690, 7736-7741: an anonymous function no binding names is walked as part of its owner.
#[test]
fn an_unbound_anonymous_function_keeps_its_calls_with_the_owner() {
    let result = typescript("function f() { list.map(function () { g(); }); }");
    assert_eq!(calls_from(&result, "f"), ["list.map", "g"]);
}
