// codechi:test zit
//! `cpp_operator_call_name` on native C++ parses (f2b04c92 tree-sitter.ts:6024-6069, #1247).

use super::cpp_operator_call_name::cpp_operator_call_name;
use crate::tree_sitter::members_types::sibling_test_support::find;
use crate::tree_sitter::members_types::sibling_test_support::with_syntax;
use crate::tree_sitter::WalkSource;

/// The operator call name of the body's first call, read as the walker reads it (`function` field or first child).
fn operator_name(body: &str) -> Option<String> {
    let source = format!("void f() {{ {body} }}");
    let mut name = None;
    with_syntax("cpp", &source, |root| {
        let call = find(root, "call_expression").expect("call");
        let func = call.child_by_field_name("function").or_else(|| call.named_child(0)).expect("callee");
        name = cpp_operator_call_name(call, func, &WalkSource::utf8(&source));
    });
    name
}

// Pinned (tree-sitter.ts:6035-6040, 6058-6060): the ERROR-wrapped operator_name joins the receiver, `->` as `.`.
#[test]
fn explicit_operator_call_names_receiver_and_operator() {
    assert_eq!(operator_name("a.operator+(b);").as_deref(), Some("a.operator+"));
    assert_eq!(operator_name("p->operator+(b);").as_deref(), Some("p.operator+"));
}

// Pinned (tree-sitter.ts:6060): `this` keeps the bare operator name.
#[test]
fn this_receiver_keeps_the_bare_operator() {
    assert_eq!(operator_name("this->operator+(b);").as_deref(), Some("operator+"));
}

// Pinned (tree-sitter.ts:6046-6047): a spaced symbolic operator is written compact.
#[test]
fn spaced_symbolic_operator_is_compacted() {
    assert_eq!(operator_name("it.operator * ();").as_deref(), Some("it.operator*"));
}

// Pinned (tree-sitter.ts:6059): a receiver that is no name or member chain emits nothing (an empty name).
#[test]
fn non_chain_receiver_gives_an_empty_name() {
    assert_eq!(operator_name("(*it).operator+(b);").as_deref(), Some(""));
}

// Pinned (tree-sitter.ts:6035-6041): a call with no ERROR-wrapped operator_name is no operator call.
#[test]
fn ordinary_call_is_no_operator_call() {
    assert_eq!(operator_name("g(1);"), None);
}
