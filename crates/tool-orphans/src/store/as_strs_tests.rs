// codechi:test zit
use super::as_strs::as_strs;
use super::fake_reads_tests::ids;

#[test]
fn borrows_each_id_in_order() {
    assert_eq!(as_strs(&ids(&["b", "a", "b"])), vec!["b", "a", "b"]);
}

#[test]
fn no_ids_borrow_nothing() {
    assert!(as_strs(&[]).is_empty());
}
