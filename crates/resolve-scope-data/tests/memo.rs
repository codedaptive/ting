use resolve_scope_data::{Memo, RustMemo};

#[test]
fn put_returns_the_value_and_a_second_put_replaces_it() {
    let memo: Memo<String> = Memo::default();
    assert_eq!(memo.put("k".into(), "one".into()), "one");
    assert_eq!(memo.put("k".into(), "two".into()), "two");
    assert_eq!(memo.get("k").as_deref(), Some("two"));
}

#[test]
fn clear_discards_cached_answers_and_visibility_marks() {
    let mut scope = RustMemo::default();
    assert_eq!(scope.chains.get("name"), None);
    scope.chains.put("name".into(), vec!["a".into()]);
    scope.typed.lock().unwrap().insert("name".into());
    scope.scoped.lock().unwrap().insert("name".into());
    assert_eq!(scope.chains.get("name").unwrap(), ["a"]);
    scope.clear();
    assert_eq!(scope.chains.get("name"), None);
    assert!(scope.typed.lock().unwrap().is_empty());
    assert!(scope.scoped.lock().unwrap().is_empty());
    scope.clear();
    assert!(scope.typed.lock().unwrap().is_empty());
}

#[test]
fn a_poisoned_cache_remains_a_miss() {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::panic::catch_unwind;
    static TRIP: AtomicBool = AtomicBool::new(false);
    struct Value;
    impl Clone for Value {
        fn clone(&self) -> Self {
            assert!(!TRIP.load(Ordering::Relaxed));
            Self
        }
    }
    let memo = Memo::default();
    memo.put("key".into(), Value);
    TRIP.store(true, Ordering::Relaxed);
    assert!(catch_unwind(|| memo.get("key")).is_err());
    TRIP.store(false, Ordering::Relaxed);
    assert!(memo.get("key").is_none());
    memo.put("new".into(), Value);
    assert!(memo.get("new").is_none());
}
