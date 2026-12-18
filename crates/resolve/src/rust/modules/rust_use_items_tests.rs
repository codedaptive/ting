// codechi:test rit
use super::rust_use_items::rust_use_items;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn every_use_of_the_name_in_the_file_or_none_without_one() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    assert_eq!(rust_use_items("take", "src/caller.rs", cx).map(|ids| ids.len()), Some(1));
    assert_eq!(rust_use_items("deep", "src/caller.rs", cx).map(|ids| ids.len()), Some(1));
    assert_eq!(rust_use_items("Thing", "src/caller.rs", cx).map(|ids| ids.len()), Some(0));
    assert_eq!(rust_use_items("unbound", "src/caller.rs", cx), None);
}
