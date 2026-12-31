// codechi:test rit
use super::match_rust_use_bound_name::match_rust_use_bound_name;
use super::rust_scoped_key::rust_scoped_key;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_renamed_use_is_the_item_its_path_names_and_the_gate_admits_it() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let r = p.at("renamed", CALLS, 11, 4);
    let got = match_rust_use_bound_name(&r, cx).expect("answered").expect("an edge");
    assert_eq!(got.target_node_id, p.named("src/util.rs", "other").id);
    assert_eq!(got.confidence, 0.9);
    assert!(memo.scoped.lock().unwrap().contains(&rust_scoped_key(&r)));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_call_to_a_parameter_is_no_edge() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert_eq!(match_rust_use_bound_name(&p.at("shadow", CALLS, 12, 4), cx), Some(None));
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_plain_use_and_other_languages_leave_it_to_the_other_strategies() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    assert_eq!(match_rust_use_bound_name(&p.at("take", CALLS, 7, 4), cx), None);
    let mut swift = p.at("renamed", CALLS, 11, 4);
    swift.language = Language::Swift;
    assert_eq!(match_rust_use_bound_name(&swift, cx), None);
}
