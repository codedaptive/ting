// codechi:test zit
//! `remember` keeps one answer per key and lets the work ask the same map again.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::Mutex;

use super::remember::remember;

#[test]
fn csharp_remember_works_out_each_key_once() {
    let map = Mutex::new(HashMap::new());
    let runs = Cell::new(0);
    let count = || {
        runs.set(runs.get() + 1);
        7
    };
    assert_eq!(remember(&map, "a", count), 7);
    assert_eq!(remember(&map, "a", || 9), 7);
    assert_eq!(remember(&map, "b", || 9), 9);
    assert_eq!(runs.get(), 1);
}

#[test]
fn csharp_remember_lets_the_work_ask_another_key() {
    let map = Mutex::new(HashMap::new());
    let child = remember(&map, "child", || remember(&map, "parent", || 1) + 1);
    assert_eq!((child, map.lock().unwrap().get("parent").copied()), (2, Some(1)));
}
