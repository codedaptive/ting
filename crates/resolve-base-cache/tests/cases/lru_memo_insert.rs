//! `LruMemo::insert`: bounded by the capacity, the oldest entry evicted, a key replaced in place.

use resolve_base_cache::lru_memo::LruMemo;

#[test]
fn inserting_a_key_again_replaces_its_answer() {
    let mut memo = LruMemo::new(2);
    memo.insert("a", 1);
    memo.insert("a", 5);
    memo.insert("b", 2);
    assert_eq!(memo.get("a"), Some(5), "a holds one place: b fits beside it");
}

#[test]
fn a_capacity_of_zero_keeps_nothing() {
    let mut memo = LruMemo::new(0);
    memo.insert("a", 1);
    assert_eq!(memo.get("a"), None);
}
