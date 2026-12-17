// codechi:test zit
//! `LruMemo::new`: empty, with the capacity given.

use super::lru_memo::LruMemo;

#[test]
fn a_new_memo_is_empty() {
    let mut memo: LruMemo<u8> = LruMemo::new(3);
    assert_eq!(memo.capacity, 3);
    assert!(memo.entries.is_empty());
    assert_eq!(memo.get("a"), None);
}
