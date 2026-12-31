// codechi:test rit
//! `is_cpp_declared_type_ref`: the C/C++ declared-type route's gate.

use super::is_cpp_declared_type_ref::is_cpp_declared_type_ref;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::shared::{EdgeKind, Language, NodeKind};

fn holder(kind: NodeKind, language: Language) -> MemoryContext {
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("holder", kind, "Owner", "Owner", "a.h", language, 1));
    ctx
}

fn references(language: Language) -> ::resolve_base::types::UnresolvedRef {
    uref("holder", "T", EdgeKind::References.into(), "a.h", language, 2)
}

#[test]
fn zut_cpp_declared_gate_c_struct_reference_is_admitted() {
    assert!(is_cpp_declared_type_ref(&references(Language::C), &holder(NodeKind::Struct, Language::C)));
}

#[test]
fn zut_cpp_declared_gate_objc_holder_is_rejected() {
    assert!(!is_cpp_declared_type_ref(&references(Language::C), &holder(NodeKind::Struct, Language::Objc)));
}

#[test]
fn zut_cpp_declared_gate_calls_are_rejected() {
    let r = uref("holder", "T", EdgeKind::Calls.into(), "a.h", Language::C, 2);
    assert!(!is_cpp_declared_type_ref(&r, &holder(NodeKind::Struct, Language::C)));
}

#[test]
fn zut_cpp_declared_gate_function_holder_is_rejected() {
    assert!(!is_cpp_declared_type_ref(&references(Language::C), &holder(NodeKind::Function, Language::C)));
}
