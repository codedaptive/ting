// codechi:test zit
use super::{cached_table::cached_table, test_support::route};
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Mutex;

#[test]
fn zut_table_is_rebuilt_when_the_nodes_differ() {
    let cache = Mutex::new((vec![route("/a")], "old".to_string()));
    let guard = cached_table(&cache, vec![route("/b")], |nodes| format!("built from {}", nodes[0].name));
    assert_eq!(guard.0, vec![route("/b")]);
    assert_eq!(guard.1, "built from /b");
}

#[test]
fn zut_table_is_kept_when_the_nodes_are_equal() {
    let cache = Mutex::new((vec![route("/a")], "old".to_string()));
    let guard = cached_table(&cache, vec![route("/a")], |_| panic!("an unchanged table is not rebuilt"));
    assert_eq!(guard.1, "old");
}

#[test]
fn zut_a_poisoned_cache_is_recovered_and_still_rebuilt() {
    let cache = Mutex::new((Vec::new(), "old".to_string()));
    let poisoned = catch_unwind(AssertUnwindSafe(|| {
        let _held = cache.lock();
        panic!("poison the cache");
    }));
    assert!(poisoned.is_err() && cache.is_poisoned());
    let guard = cached_table(&cache, vec![route("/a")], |_| "rebuilt".to_string());
    assert_eq!(guard.1, "rebuilt");
}
