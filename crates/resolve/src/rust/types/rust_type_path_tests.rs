// codechi:test rit
use super::rust_type_path;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::RustCaller;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn use_renames_expand_to_the_original_item_and_path() {
    let p = RustCaller::new();
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &p.ctx,
        memo: &memo,
    };
    assert_eq!(
        rust_type_path("renamed", &[], "src/caller.rs", 0, cx),
        (vec!["crate".into(), "util".into()], "other".into(), true)
    );
    assert_eq!(
        rust_type_path("Absent", &[], "src/caller.rs", 0, cx),
        (vec![], "Absent".into(), false)
    );
}
