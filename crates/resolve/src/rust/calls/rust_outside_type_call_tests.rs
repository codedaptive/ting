// codechi:test rit
//! Sibling unit tests of `rust_outside_type_call`: a std method on a std owner is no project call (the std check comes
//! first), and a method no project impl declares for the owner is no call either.

use super::rust_outside_type_call::rust_outside_type_call;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;

const CALL: ReferenceKind = ReferenceKind::Edge(EdgeKind::Calls);

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_std_method_on_a_std_owner_is_no_project_call() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("as_ref", CALL, 17, 4);
    assert!(rust_outside_type_call("NonNull", "", false, "as_ref", &r, cx).is_none());
}

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_method_no_project_impl_declares_for_the_owner_is_no_call() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    let r = p.at("run", CALL, 17, 4);
    assert!(rust_outside_type_call("Frobnicate", "", false, "run", &r, cx).is_none());
}
