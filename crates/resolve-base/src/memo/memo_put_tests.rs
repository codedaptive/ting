// codechi:test zit
use super::memo::Memo;

#[test]
fn put_returns_the_value_and_a_second_put_replaces_it() {
    let memo: Memo<String> = Memo::default();
    assert_eq!(memo.put("k".into(), "one".into()), "one");
    assert_eq!(memo.put("k".into(), "two".into()), "two");
    assert_eq!(memo.get("k").as_deref(), Some("two"));
}
