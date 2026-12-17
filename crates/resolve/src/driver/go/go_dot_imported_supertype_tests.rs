// codechi:test rit
use crate::driver::go::{go_dot_imported_supertype, GoMemo};
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn dot_imported_supertype_retargets_the_answer() {
    // Fork name-matcher.ts:26800-26809.
    let mut ctx = MemoryContext::default();
    ctx.add_disk_file("go.mod", "module example.com/project\n");
    ctx.add_file("mux.go", "package chi\nimport . \"example.com/project/middleware\"\ntype Mux struct { Handler }\n");
    ctx.add_file("middleware/handler.go", "package middleware\ntype Handler interface {}\n");
    ctx.add_file("other/handler.go", "package other\ntype Handler struct {}\n");
    ctx.add_node(node("imported", NodeKind::Interface, "Handler", "Handler", "middleware/handler.go", Language::Go, 2));
    ctx.add_node(node("other", NodeKind::Struct, "Handler", "Handler", "other/handler.go", Language::Go, 2));
    let mut r = uref("mux", "Handler", EdgeKind::Extends.into(), "mux.go", Language::Go, 3);
    r.column = 18;
    let found = ResolvedRef::new(&r, "other", 0.8, ResolvedBy::ExactMatch);
    let mut expected = found.clone();
    expected.target_node_id = "imported".into();
    assert_eq!(go_dot_imported_supertype(found, &r, &ctx, &GoMemo::default()), Some(expected));
}

#[test]
fn external_dot_import_leaves_embedding_unresolved() {
    // Fork name-matcher.ts:26783-26790,26800-26805.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\nimport . \"outside.example/pkg\"\ntype Mux struct { Handler }\n");
    ctx.add_node(node("other", NodeKind::Struct, "Handler", "Handler", "other/handler.go", Language::Go, 1));
    let mut r = uref("mux", "Handler", EdgeKind::Extends.into(), "mux.go", Language::Go, 3);
    r.column = 18;
    let found = ResolvedRef::new(&r, "other", 0.8, ResolvedBy::ExactMatch);
    assert_eq!(go_dot_imported_supertype(found, &r, &ctx, &GoMemo::default()), None);
}
