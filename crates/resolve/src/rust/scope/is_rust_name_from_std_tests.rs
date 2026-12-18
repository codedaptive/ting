// codechi:test rit
use super::is_rust_name_from_std::is_rust_name_from_std;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_supertype_a_use_takes_from_std_is_stds_and_a_project_use_is_not() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let display = p.at("Display", ReferenceKind::Edge(EdgeKind::Implements), 18, 5);
    assert!(is_rust_name_from_std(&display, cx));
    assert!(!is_rust_name_from_std(&p.at("take", ReferenceKind::Edge(EdgeKind::Calls), 7, 4), cx));
}
