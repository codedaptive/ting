// codechi:test rit
use super::rust_bound_in_scope::rust_bound_in_scope;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const CALLS: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn another_files_item_is_in_scope_through_a_use_that_binds_it() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let take = p.named("src/util.rs", "take");
    assert!(rust_bound_in_scope(&take, &p.at("take", CALLS, 7, 4), cx, Some("    take();")));
    let private = p.named("src/util.rs", "private_helper");
    let r = p.at("private_helper", CALLS, 9, 4);
    assert!(!rust_bound_in_scope(&private, &r, cx, Some("    private_helper();")));
}

/// Fork-wrong, the fork's answer: `use crate::util::other as renamed;` binds `other` as well as `renamed` (the
/// fork's `leaves` reads the name before `as` too), so a bare `other()` is in scope.
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn fork_a_renamed_uses_original_name_stays_in_scope() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let other = p.named("src/util.rs", "other");
    assert!(rust_bound_in_scope(&other, &p.at("other", CALLS, 8, 4), cx, Some("    other();")));
}

/// Correct: a rename binds the alias alone; `other` is no name in the caller's scope.
#[test]
#[ignore = "fork-wrong: the fork binds a renamed use's original name too"]
fn correct_a_renamed_uses_original_name_is_out_of_scope() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &p.ctx, memo: &memo };
    let other = p.named("src/util.rs", "other");
    assert!(!rust_bound_in_scope(&other, &p.at("other", CALLS, 8, 4), cx, Some("    other();")));
}
