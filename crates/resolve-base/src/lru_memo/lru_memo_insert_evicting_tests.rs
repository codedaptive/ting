// codechi:test zit
//! `LruMemo::insert_evicting`: hands back the entry a full memo evicts, and nothing when no entry goes.

use super::lru_memo::LruMemo;

#[test]
fn an_insert_hands_back_the_entry_it_evicts() {
    let mut memo = LruMemo::new(2);
    assert_eq!(memo.insert_evicting("a", 1), None, "room for a");
    assert_eq!(memo.insert_evicting("b", 2), None, "room for b");
    assert_eq!(memo.insert_evicting("a", 3), None, "a replaced in place");
    let evicted = memo.insert_evicting("c", 4).map(|(key, value)| (key.to_string(), value));
    assert_eq!(evicted, Some(("b".to_string(), 2)), "b was the least recently used");
    let mut empty = LruMemo::new(0);
    assert_eq!(empty.insert_evicting("a", 1), None, "a capacity of 0 keeps and hands back nothing");
}
