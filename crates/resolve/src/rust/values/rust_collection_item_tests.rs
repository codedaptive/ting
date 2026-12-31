// codechi:test rit
use super::rust_collection_item;
use crate::rust::RustCx;
use crate::rust::RustMemo;
use crate::test_support::rust_project;
#[test]
#[ignore = "wider than a unit test: runs the extract crate"]
fn std_items_are_not_inferred_for_a_project_namesake() {
    let ctx = rust_project(&[("src/lib.rs", "pub struct Vec<T>(T);\n")]);
    let memo = RustMemo::default();
    let cx = RustCx {
        ctx: &ctx,
        memo: &memo,
    };
    assert!(rust_collection_item("Vec<Item>", None, cx).is_none());
    assert_eq!(
        rust_collection_item("HashMap<Key, Val>", Some("keys"), cx).as_deref(),
        Some("Key")
    );
    assert_eq!(
        rust_collection_item("HashMap<Key, Val>", None, cx).as_deref(),
        Some("(Key, Val)")
    );
}
