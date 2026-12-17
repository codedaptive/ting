// codechi:test rit
//! C include references through the driver's import strategy.

use super::JsImportResolver;
use crate::context::MemoryContext;
use crate::driver::ImportStrategy;
use crate::test_support::{node, uref};
use crate::types::{ResolvedBy, UnresolvedRef};
use ::shared::{EdgeKind, Language, NodeKind, ReferenceKind};

fn reference(name: &str, kind: EdgeKind) -> UnresolvedRef {
    uref("caller", name, ReferenceKind::Edge(kind), "app/main.c", Language::C, 1)
}

fn file(ctx: &mut MemoryContext, path: &str, id: &str) {
    ctx.add_file(path, "");
    let name = path.rsplit('/').next().unwrap();
    ctx.add_node(node(id, NodeKind::File, name, name, path, Language::C, 1));
}

// import-resolver.ts:3200-3224
#[test]
fn sibling_include_wins_over_include_directory() {
    let mut ctx = MemoryContext::default();
    file(&mut ctx, "app/foo.h", "sibling");
    file(&mut ctx, "include/foo.h", "include");
    let found = ImportStrategy::resolve_via_import(&JsImportResolver::new(), &reference("foo.h", EdgeKind::Imports), &ctx).unwrap();
    assert_eq!(found.target_node_id, "sibling");
    assert_eq!(found.confidence, 0.92);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

// import-resolver.ts:3225-3237
#[test]
fn include_directory_file_node_links_at_lower_confidence() {
    let mut ctx = MemoryContext::default();
    file(&mut ctx, "include/foo.h", "include");
    let found = ImportStrategy::resolve_via_import(&JsImportResolver::new(), &reference("foo.h", EdgeKind::Imports), &ctx).unwrap();
    assert_eq!(found.target_node_id, "include");
    assert_eq!(found.confidence, 0.9);
    assert_eq!(found.resolved_by, ResolvedBy::Import);
}

// import-resolver.ts:3225-3238
#[test]
fn resolved_header_without_file_node_is_not_an_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("include/foo.h", "");
    ctx.add_node(node("not-file", NodeKind::Function, "foo.h", "foo.h", "include/foo.h", Language::C, 1));
    assert!(ImportStrategy::resolve_via_import(&JsImportResolver::new(), &reference("foo.h", EdgeKind::Imports), &ctx).is_none());
}

// import-resolver.ts:3207-3208
#[test]
fn c_call_is_not_treated_as_an_include() {
    let mut ctx = MemoryContext::default();
    file(&mut ctx, "app/foo.h", "sibling");
    assert!(ImportStrategy::resolve_via_import(&JsImportResolver::new(), &reference("foo.h", EdgeKind::Calls), &ctx).is_none());
}
