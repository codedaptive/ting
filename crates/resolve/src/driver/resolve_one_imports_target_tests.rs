// codechi:test rit
//! The final target gate applies to answers from the import strategy.

use super::ReferenceResolver;
use ::resolve_base::context::ResolutionContext;
use ::resolve_base::driver::ImportStrategy;
use ::resolve_base::test_support::{context_of, node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

struct Fixed;

impl ImportStrategy for Fixed {
    fn resolve_via_import(&self, r: &UnresolvedRef, _: &dyn ResolutionContext) -> Option<ResolvedRef> {
        Some(ResolvedRef::new(r, "target", 0.95, ResolvedBy::Import))
    }

    fn admits(&self, _: &UnresolvedRef, _: &dyn ResolutionContext) -> bool {
        true
    }
}

fn resolve(kind: NodeKind, target_file: &str, edge: EdgeKind) -> Option<String> {
    let ctx = context_of(vec![node(
        "target", kind, "declaration", "declaration", target_file, Language::Typescript, 1,
    )]);
    let r = uref("caller", "alias", edge.into(), "src/main.ts", Language::Typescript, 5);
    ReferenceResolver::new(&ctx).with_imports(&Fixed).resolve_one(&r).map(|a| a.target_node_id)
}

#[test]
fn imports_refuses_method() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(resolve(NodeKind::Method, "src/other.ts", EdgeKind::Imports), None);
}

#[test]
fn imports_refuses_property() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(resolve(NodeKind::Property, "src/other.ts", EdgeKind::Imports), None);
}

#[test]
fn imports_refuses_field() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(resolve(NodeKind::Field, "src/other.ts", EdgeKind::Imports), None);
}

#[test]
fn imports_refuses_enum_member() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(resolve(NodeKind::EnumMember, "src/other.ts", EdgeKind::Imports), None);
}

#[test]
fn imports_refuses_parameter() {
    // Fork index.ts:4415; types.ts:580-582.
    assert_eq!(resolve(NodeKind::Parameter, "src/other.ts", EdgeKind::Imports), None);
}

#[test]
fn imports_refuses_own_file_import() {
    // Fork index.ts:4414.
    assert_eq!(resolve(NodeKind::Import, "src/main.ts", EdgeKind::Imports), None);
}

#[test]
fn imports_keeps_class() {
    assert_eq!(resolve(NodeKind::Class, "src/other.ts", EdgeKind::Imports), Some("target".into()));
}

#[test]
fn imports_keeps_function() {
    assert_eq!(resolve(NodeKind::Function, "src/other.ts", EdgeKind::Imports), Some("target".into()));
}

#[test]
fn imports_keeps_other_file_import() {
    assert_eq!(resolve(NodeKind::Import, "src/other.ts", EdgeKind::Imports), Some("target".into()));
}

#[test]
fn calls_keeps_method() {
    assert_eq!(resolve(NodeKind::Method, "src/other.ts", EdgeKind::Calls), Some("target".into()));
}
