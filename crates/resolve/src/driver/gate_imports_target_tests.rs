// codechi:test rit
//! The imports target gate rejects local import statements and non-importable node kinds.

use super::ReferenceResolver;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, Node, NodeKind};

fn target(kind: NodeKind, file: &str) -> Node {
    node("target", kind, "declaration", "declaration", file, Language::Typescript, 1)
}

fn gate(nodes: Vec<Node>, edge: EdgeKind, answer: Option<&str>) -> Option<String> {
    let ctx = context_of(nodes);
    let r = uref("caller", "alias", edge.into(), "src/main.ts", Language::Typescript, 5);
    let answer = answer.map(|id| ResolvedRef::new(&r, id, 0.95, ResolvedBy::Import));
    ReferenceResolver::new(&ctx).gate_imports_target(answer, &r).map(|a| a.target_node_id)
}

#[test]
fn imports_refuses_method() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(gate(vec![target(NodeKind::Method, "src/other.ts")], EdgeKind::Imports, Some("target")), None);
}

#[test]
fn imports_refuses_property() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(gate(vec![target(NodeKind::Property, "src/other.ts")], EdgeKind::Imports, Some("target")), None);
}

#[test]
fn imports_refuses_field() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(gate(vec![target(NodeKind::Field, "src/other.ts")], EdgeKind::Imports, Some("target")), None);
}

#[test]
fn imports_refuses_enum_member() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(gate(vec![target(NodeKind::EnumMember, "src/other.ts")], EdgeKind::Imports, Some("target")), None);
}

#[test]
fn imports_refuses_parameter() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(gate(vec![target(NodeKind::Parameter, "src/other.ts")], EdgeKind::Imports, Some("target")), None);
}

#[test]
fn imports_refuses_own_file_import() {
    // Fork index.ts:4414.
    assert_eq!(gate(vec![target(NodeKind::Import, "src/main.ts")], EdgeKind::Imports, Some("target")), None);
}

#[test]
fn imports_keeps_class() {
    assert_eq!(gate(vec![target(NodeKind::Class, "src/other.ts")], EdgeKind::Imports, Some("target")), Some("target".into()));
}

#[test]
fn imports_keeps_function() {
    assert_eq!(gate(vec![target(NodeKind::Function, "src/other.ts")], EdgeKind::Imports, Some("target")), Some("target".into()));
}

#[test]
fn imports_keeps_other_file_import() {
    assert_eq!(gate(vec![target(NodeKind::Import, "src/other.ts")], EdgeKind::Imports, Some("target")), Some("target".into()));
}

#[test]
fn calls_keeps_method() {
    assert_eq!(gate(vec![target(NodeKind::Method, "src/other.ts")], EdgeKind::Calls, Some("target")), Some("target".into()));
}

#[test]
fn no_answer_stays_none() {
    assert_eq!(gate(vec![target(NodeKind::Class, "src/other.ts")], EdgeKind::Imports, None), None);
}

#[test]
fn imports_keeps_answer_missing_from_context() {
    assert_eq!(gate(vec![], EdgeKind::Imports, Some("missing")), Some("missing".into()));
}
