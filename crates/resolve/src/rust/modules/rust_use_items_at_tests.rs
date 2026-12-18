// codechi:test rit
use super::rust_use_items_at::rust_use_items_at;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;
use ::resolve_base::test_support::uref;
use ::shared::EdgeKind;
use ::shared::Language;
use ::shared::ReferenceKind;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn what_the_use_in_scope_names_or_the_files_or_nothing_for_std() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    let mut call = uref("f", "deep", ReferenceKind::Edge(EdgeKind::Calls), "src/caller.rs", Language::Rust, 9);
    call.column = 4;
    assert_eq!(rust_use_items_at("deep", &call, cx).map(|ids| ids.len()), Some(1));
    assert_eq!(rust_use_items_at("fs", &call, cx).map(|ids| ids.len()), Some(0));
    call.line = 1;
    call.column = 0;
    assert_eq!(rust_use_items_at("deep", &call, cx).map(|ids| ids.len()), Some(1));
}
