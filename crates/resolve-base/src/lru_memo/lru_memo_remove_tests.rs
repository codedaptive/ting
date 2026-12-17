// codechi:test zit
//! `LruMemo::remove`: the key's answer and its recency stamp both go.

use super::lru_memo::LruMemo;

#[test]
fn a_removed_key_misses_and_frees_its_place() {
    let mut memo = LruMemo::new(2);
    memo.insert("a", 1);
    memo.insert("b", 2);
    memo.remove("a");
    memo.remove("missing");
    assert_eq!(memo.get("a"), None);
    assert_eq!(memo.entries.len(), 1);
    memo.insert("c", 3);
    assert_eq!(memo.get("b"), Some(2), "removing a made room: nothing evicted");
    assert_eq!(memo.get("c"), Some(3));
}
