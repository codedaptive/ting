// codechi:test rit
use super::rust_variant_in_scope::rust_variant_in_scope;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_bare_variant_is_in_scope_through_a_use_of_it_only() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let fast = p.named("src/models.rs", "Fast");
    assert!(rust_variant_in_scope(&fast, &p.at("Fast", CALLS, 13, 12), cx));
    assert!(!rust_variant_in_scope(&p.named("src/models.rs", "Slow"), &p.at("Slow", CALLS, 15, 12), cx));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_variant_is_never_where_a_type_is_named() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let fast = p.named("src/models.rs", "Fast");
    assert!(!rust_variant_in_scope(&fast, &p.at("Fast", ReferenceKind::Edge(EdgeKind::References), 13, 12), cx));
}
