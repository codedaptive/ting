//! C include references through the driver's import strategy.

use resolve_base_resolver::JsImportResolver;
use resolve_context_memory::MemoryContext;
use resolve_base_model::driver::ImportStrategy;
use resolve_base_model::test_support::uref;
use shared_model::fixtures::node;
use resolve_base_model::types::{ResolvedBy, UnresolvedRef};
use ::shared_model::{EdgeKind, Language, NodeKind, ReferenceKind};

fn reference(name: &str, kind: EdgeKind) -> UnresolvedRef {
    uref("caller", name, ReferenceKind::Edge(kind), "app/main.c", Language::C, 1)
}

fn file(ctx: &mut MemoryContext, path: &str, id: &str) {
    ctx.add_file(path, "");
    let name = path.rsplit('/').next().unwrap();
    ctx.add_node(node(id, NodeKind::File, name, name, path, Language::C, 1));
}

#[test]
fn sibling_headers_take_priority_and_have_higher_confidence() {
    for (sibling, target, score) in [(true, "sibling", 0.92), (false, "include", 0.9)] {
        let mut ctx = MemoryContext::default();
        if sibling {
            file(&mut ctx, "app/foo.h", "sibling");
        }
        file(&mut ctx, "include/foo.h", "include");
        let resolver = JsImportResolver::new();
        let found = ImportStrategy::resolve_via_import(&resolver, &reference("foo.h", EdgeKind::Imports), &ctx).unwrap();
        assert_eq!(found.target_node_id, target);
        assert_eq!(found.confidence, score);
        assert_eq!(found.resolved_by, ResolvedBy::Import);
        assert!(ImportStrategy::resolve_via_import(&resolver, &reference("foo.h", EdgeKind::Calls), &ctx).is_none());
    }
}

#[test]
fn resolved_header_without_file_node_is_not_an_edge() {
    let mut ctx = MemoryContext::default();
    ctx.add_file("include/foo.h", "");
    ctx.add_node(node("not-file", NodeKind::Function, "foo.h", "foo.h", "include/foo.h", Language::C, 1));
    assert!(ImportStrategy::resolve_via_import(&JsImportResolver::new(), &reference("foo.h", EdgeKind::Imports), &ctx).is_none());
}
