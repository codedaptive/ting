// codechi:test rit
use super::rust_method_owners;
use ::resolve_base::context::ResolutionContext;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
use ::resolve_base::test_support::source_ref;
use ::shared::EdgeKind;
use ::shared::ReferenceKind;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn two_owners_with_the_method_are_unread_not_ranked_by_proximity() {
    let src = "pub struct Thing;\nimpl Thing {\n pub fn open(&self) {}\n}\n";
    let caller = "fn f() { here(); }";
    let ctx = rust_project(&[("src/a.rs", src), ("src/b.rs", src), ("src/c.rs", caller)]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    let r = source_ref(
        caller,
        "here()",
        "open",
        "f",
        "src/c.rs",
        ReferenceKind::Edge(EdgeKind::Calls),
    );
    assert!(rust_method_owners("Thing", "open", &ctx.get_nodes_by_name("Thing"), &r, cx).is_none());
}
