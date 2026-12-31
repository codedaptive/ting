// codechi:test rit
use super::declares_rust_variant::declares_rust_variant;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;
use ::shared::NodeKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn an_enum_declares_its_own_variants_only() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mode = ctx.get_nodes_by_name("Mode").into_iter().find(|n| n.kind == NodeKind::Enum).expect("enum");
    let other = ctx.get_nodes_by_name("Other").remove(0);
    assert!(declares_rust_variant(&mode, "Fast", cx));
    assert!(!declares_rust_variant(&mode, "Medium", cx));
    assert!(!declares_rust_variant(&other, "Fast", cx));
}
