// codechi:test rit
use super::rust_glob_scope::rust_glob_scope;
use ::resolve_base::context::ResolutionContext;
use crate::rust::uses::rust_uses_of;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn a_glob_brings_in_the_item_its_module_passes_on() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let call = uref("f", "lone", ReferenceKind::Edge(EdgeKind::Calls), "src/caller.rs", Language::Rust, 8);
    let uses = rust_uses_of("src/caller.rs", cx);
    let lone = ctx.get_nodes_by_name("lone").remove(0);
    let secret = ctx.get_nodes_by_name("secret").remove(0);
    assert!(rust_glob_scope("lone", &lone, &uses, &call, cx));
    assert!(!rust_glob_scope("secret", &secret, &uses, &call, cx));
}
