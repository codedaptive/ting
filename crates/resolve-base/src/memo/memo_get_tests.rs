// codechi:test zit
use super::memo::Memo;

#[test]
fn a_missing_key_is_a_miss_and_a_put_one_comes_back() {
    let memo: Memo<u32> = Memo::default();
    assert_eq!(memo.get("a"), None);
    memo.put("a".into(), 7);
    assert_eq!(memo.get("a"), Some(7));
    assert_eq!(memo.get("b"), None);
}
