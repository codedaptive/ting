use std::cell::Cell;
use std::sync::{Arc, Mutex};

use super::shared_key::SharedKey;
use super::shared_or_open::shared_or_open;

fn key(name: &str) -> SharedKey {
    SharedKey {
        identity: (0, 0),
        path: name.into(),
        below: None,
    }
}

#[test]
fn reuse_lasts_only_while_held_and_dead_entries_are_pruned() {
    let registry = Mutex::default();
    let calls = Cell::new(0);
    let open = || {
        calls.set(calls.get() + 1);
        Ok::<_, ()>(Arc::new(String::new()))
    };
    let first = shared_or_open(&registry, key("a"), open).unwrap();
    let second = shared_or_open(&registry, key("a"), open).unwrap();
    assert!(Arc::ptr_eq(&first, &second));
    assert_eq!(calls.get(), 1);
    drop((first, second));
    assert!(registry.lock().unwrap().get(&key("a")).unwrap().upgrade().is_none());
    let reopened = shared_or_open(&registry, key("a"), open).unwrap();
    assert_eq!(calls.get(), 2);
    drop(reopened);
    let other = shared_or_open(&registry, key("b"), open).unwrap();
    assert_eq!(registry.lock().unwrap().len(), 1);
    assert_eq!(Arc::strong_count(&other), 1);
}

#[test]
fn failed_open_leaves_no_entry() {
    let registry = Mutex::default();
    let result = shared_or_open(&registry, key("a"), || Err::<Arc<String>, _>("failed"));
    assert_eq!(result, Err("failed"));
    assert!(registry.lock().unwrap().is_empty());
}
