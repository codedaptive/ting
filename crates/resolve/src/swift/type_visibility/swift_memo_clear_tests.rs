// codechi:test rit
use super::swift_memo::SwiftMemo;

#[test]
fn clear_forgets_every_answer() {
    let mut memo = SwiftMemo::default();
    memo.extension.put("n".into(), true);
    memo.clauses.put("n".into(), vec!["P".into()]);
    memo.clear();
    assert_eq!(memo.extension.get("n"), None);
    assert_eq!(memo.clauses.get("n"), None);
}
