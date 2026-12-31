// codechi:test rit
use super::rust_memo::RustMemo;

#[test]
fn clear_forgets_every_entry() {
    let mut memo = RustMemo::default();
    memo.path_targets.put("k".into(), Some("id".into()));
    if let Ok(mut scoped) = memo.scoped.lock() {
        scoped.insert("r".into());
    }
    if let Ok(mut typed) = memo.typed.lock() {
        typed.insert("r".into());
    }
    memo.chains
        .put("r".into(), vec!["self".into(), "store()".into()]);
    memo.clear();
    assert_eq!(memo.path_targets.get("k"), None);
    assert!(memo.scoped.lock().is_ok_and(|s| s.is_empty()));
    assert!(memo.typed.lock().is_ok_and(|s| s.is_empty()));
    assert!(memo.chains.get("r").is_none());
}
