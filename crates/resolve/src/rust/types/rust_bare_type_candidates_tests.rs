// codechi:test rit
use super::rust_bare_type_candidates;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn own_file_types_precede_outside_and_proximity_fallbacks() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("Thing", ReferenceKind::Edge(EdgeKind::References), 17, 0);
    let (nodes, outside) =
        rust_bare_type_candidates(p.ctx.get_nodes_by_name("Thing"), "Thing", &r, cx);
    assert!(!outside);
    assert_eq!(nodes.len(), 1);
    assert_eq!(nodes[0].file_path, "src/caller.rs");
    assert!(rust_bare_type_candidates(vec![], "String", &r, cx).1);
}
