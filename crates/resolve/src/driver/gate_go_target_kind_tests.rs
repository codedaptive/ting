// codechi:test rit
use crate::driver::ReferenceResolver;
use ::resolve_base::context::MemoryContext;
use ::resolve_base::test_support::{node, uref};
use ::resolve_base::types::{ResolvedBy, ResolvedRef};
use ::shared::{EdgeKind, Language, NodeKind};

#[test]
fn unknown_qualified_struct_field_is_rejected() {
    // Fork index.ts:4423-4424.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\ntype Mux struct { field clientv3.KV }\n");
    ctx.add_node(node("mux", NodeKind::Struct, "Mux", "Mux", "mux.go", Language::Go, 2));
    ctx.add_node(node("target", NodeKind::Struct, "KV", "KV", "other.go", Language::Go, 1));
    let mut r = uref("mux", "KV", EdgeKind::References.into(), "mux.go", Language::Go, 2);
    r.column = 33;
    let found = ResolvedRef::new(&r, "target", 0.8, ResolvedBy::ExactMatch);
    assert_eq!(ReferenceResolver::new(&ctx).gate_go_target_kind(Some(found), &r), None);
}

#[test]
fn unknown_qualified_supertype_is_rejected() {
    // Fork index.ts:4446.
    let mut ctx = MemoryContext::default();
    ctx.add_file("mux.go", "package chi\ntype Mux struct { clientv3.KV }\n");
    ctx.add_node(node("mux", NodeKind::Struct, "Mux", "Mux", "mux.go", Language::Go, 2));
    ctx.add_node(node("target", NodeKind::Interface, "KV", "KV", "other.go", Language::Go, 1));
    let mut r = uref("mux", "KV", EdgeKind::Extends.into(), "mux.go", Language::Go, 2);
    r.column = 27;
    let found = ResolvedRef::new(&r, "target", 0.8, ResolvedBy::ExactMatch);
    assert_eq!(ReferenceResolver::new(&ctx).gate_go_target_kind(Some(found), &r), None);
}

#[test]
fn non_go_reference_preserves_the_entire_answer() {
    // Fork index.ts:4429-4431 applies only to Go.
    let mut ctx = MemoryContext::default();
    ctx.add_node(node("method", NodeKind::Method, "handler", "C::handler", "a.ts", Language::Typescript, 1));
    let r = uref("caller", "handler", EdgeKind::References.into(), "a.ts", Language::Typescript, 2);
    let found = ResolvedRef::new(&r, "method", 0.8, ResolvedBy::ExactMatch);
    assert_eq!(ReferenceResolver::new(&ctx).gate_go_target_kind(Some(found.clone()), &r), Some(found));
}
