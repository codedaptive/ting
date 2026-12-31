// codechi:test rit
//! Sibling tests for `record_cpp_fn_ptr_bindings` (f2b04c92 tree-sitter.ts:7278-7311, recordCppFnPtrBinding 7285, the
//! binding pass 7573-7594), observed on native C++ parses through the calls a bound local fans out to (6502-6514).

use crate::tree_sitter::extract_tree_sitter;
use crate::tree_sitter::members_types::native_fixture::Native;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

/// The calls emitted from the function `f` of the C++ `source`, in order.
fn calls_from_f(source: &str) -> Vec<String> {
    let native = Native {
        functions: &["function_definition"],
        name: "declarator",
        ..Native::bound("cpp", Language::Cpp)
    };
    let result = extract_tree_sitter("src/test.cpp", source, &native);
    let f = &result.nodes.iter().find(|n| n.name == "f").expect("f is extracted").id;
    result
        .unresolved_references
        .iter()
        .filter(|r| &r.from_node_id == f && r.reference_kind == ReferenceKind::Edge(EdgeKind::Calls))
        .map(|r| r.reference_name.clone())
        .collect()
}

// tree-sitter.ts:7285-7297, 7575-7584: `auto k = &kernel<int>;` binds `k` to `kernel`, template arguments stripped.
#[test]
fn an_address_of_declaration_binds_the_local_to_its_target() {
    assert_eq!(calls_from_f("void f() { auto k = &kernel<int>; k(1); }"), ["kernel"]);
}

// tree-sitter.ts:7585-7593, 7300-7310: an assignment rebinds the local; each target is kept once, in first-bound order.
#[test]
fn reassignments_add_targets_once_each() {
    let source = "void f(bool c) { auto k = &a; if (c) k = &ns::b; k = &a; k(); }";
    assert_eq!(calls_from_f(source), ["a", "ns::b"]);
}

// tree-sitter.ts:7286: a bare identifier on the right is any value copy and binds nothing.
#[test]
fn a_value_copy_binds_nothing() {
    assert_eq!(calls_from_f("void f() { auto y = g; y(); }"), ["y"]);
}

// tree-sitter.ts:7287: a `*p` dereference is no address-of and binds nothing.
#[test]
fn a_dereference_binds_nothing() {
    assert_eq!(calls_from_f("void f() { auto z = *p; z(); }"), ["z"]);
}

// tree-sitter.ts:7578-7579: a declarator that is no plain identifier, such as `*q`, binds nothing.
#[test]
fn a_pointer_declarator_binds_nothing() {
    assert_eq!(calls_from_f("void f() { int *q = &fn2; q(); }"), ["q"]);
}

// tree-sitter.ts:7299-7300: a local bound to its own name binds nothing.
#[test]
fn a_local_bound_to_itself_binds_nothing() {
    assert_eq!(calls_from_f("void f() { auto k = &k; k(); }"), ["k"]);
}

// tree-sitter.ts:7288-7296: only a name, a template function or a qualified name is a target; `&arr[0]` is not.
#[test]
fn an_address_of_an_expression_binds_nothing() {
    assert_eq!(calls_from_f("void f() { auto e = &arr[0]; e(); }"), ["e"]);
}
