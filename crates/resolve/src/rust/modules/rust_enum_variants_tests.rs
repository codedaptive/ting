// codechi:test rit
use super::rust_enum_variants::rust_enum_variants;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;
use ::shared::NodeKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_variant_written_inside_the_enum() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mode = ctx.get_nodes_by_name("Mode").into_iter().find(|n| n.kind == NodeKind::Enum).expect("enum");
    assert_eq!(rust_enum_variants(&mode, "Slow", cx).len(), 1);
    assert!(rust_enum_variants(&mode, "Other", cx).is_empty());
}
