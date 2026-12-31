// codechi:test rit
use super::rust_glob_items::rust_glob_items;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::sample_rust_project;

#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn the_ids_a_files_globs_bring_in() {
    let ctx = sample_rust_project();
    let memo = RustMemo::default();
    let cx = RustCx { ctx: &ctx, memo: &memo };
    assert_eq!(rust_glob_items("lone", "src/caller.rs", cx).map(|ids| ids.len()), Some(1));
    assert_eq!(rust_glob_items("secret", "src/caller.rs", cx).map(|ids| ids.len()), Some(0));
    assert_eq!(rust_glob_items("lone", "src/util.rs", cx), None);
}
