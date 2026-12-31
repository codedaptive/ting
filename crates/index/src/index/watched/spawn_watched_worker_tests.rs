// codechi:test zit
use std::collections::BTreeMap;
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::Duration;

use super::lock_pool::lock_pool;
use super::spawn_watched_worker::spawn_watched_worker;
use super::watched_test_support::pool;
use super::{PoolClock, VirtualClock};

fn join_all<T>(handles: Vec<(usize, JoinHandle<T>)>) -> Vec<bool> {
    handles.into_iter().map(|(_, handle)| handle.join().is_ok()).collect()
}

#[test]
fn adds_one_slot_whose_thread_takes_item_zero_and_leaves_its_result() {
    let pool = pool::<usize>(1, 1, Arc::new(VirtualClock::new()));
    let mut handles = Vec::new();
    assert!(spawn_watched_worker(&pool, &Arc::new(|i: usize| i + 100), &mut handles));
    assert_eq!(handles.iter().map(|(slot, _)| *slot).collect::<Vec<_>>(), vec![0]);
    assert_eq!(join_all(handles), vec![true]);
    let s = lock_pool(&pool);
    assert_eq!(s.slots.len(), 1);
    assert_eq!(s.slots[0].running, None);
    assert_eq!(s.next, 1);
    assert_eq!(s.ready, BTreeMap::from([(0, 100)]));
    assert_eq!(s.fresh, vec![0]);
}

#[test]
fn each_worker_gets_the_next_slot() {
    let pool = pool::<usize>(0, 1, Arc::new(VirtualClock::new()));
    let work = Arc::new(|i: usize| i);
    let mut handles = Vec::new();
    assert!(spawn_watched_worker(&pool, &work, &mut handles));
    assert!(spawn_watched_worker(&pool, &work, &mut handles));
    assert_eq!(handles.iter().map(|(slot, _)| *slot).collect::<Vec<_>>(), vec![0, 1]);
    assert_eq!(join_all(handles), vec![true, true]);
    assert_eq!(lock_pool(&pool).slots.len(), 2);
}

#[test]
fn stamps_the_item_with_the_pools_clock_when_its_thread_takes_it() {
    let clock = Arc::new(VirtualClock::new());
    clock.skip(Duration::from_secs(5));
    let pool = pool::<Option<(usize, Duration)>>(1, 1, clock);
    let seen = Arc::clone(&pool);
    let work = Arc::new(move |_: usize| lock_pool(&seen).slots[0].running);
    let mut handles = Vec::new();
    assert!(spawn_watched_worker(&pool, &work, &mut handles));
    assert_eq!(join_all(handles), vec![true]);
    assert_eq!(lock_pool(&pool).ready[&0], Some((0, Duration::from_secs(5))));
}

#[test]
fn a_panicking_item_stops_the_pool_and_frees_its_slot() {
    let pool = pool::<usize>(2, 2, Arc::new(VirtualClock::new()));
    let mut handles = Vec::new();
    assert!(spawn_watched_worker(&pool, &Arc::new(|_: usize| -> usize { panic!("item 0") }), &mut handles));
    assert_eq!(join_all(handles), vec![false]);
    let s = lock_pool(&pool);
    assert!(s.stop);
    assert_eq!(s.slots[0].running, None);
    assert_eq!(s.next, 1);
    assert!(s.ready.is_empty());
}

#[test]
fn an_abandoned_item_drops_its_result_and_ends_its_thread() {
    let pool = pool::<usize>(2, 2, Arc::new(VirtualClock::new()));
    let seen = Arc::clone(&pool);
    let work = Arc::new(move |i: usize| {
        lock_pool(&seen).slots[0].abandoned = true;
        i + 100
    });
    let mut handles = Vec::new();
    assert!(spawn_watched_worker(&pool, &work, &mut handles));
    assert_eq!(join_all(handles), vec![true]);
    let s = lock_pool(&pool);
    assert!(s.ready.is_empty());
    assert!(s.fresh.is_empty());
    assert_eq!(s.next, 1, "item 1 is left for another thread");
    assert!(!s.stop);
}

#[test]
fn a_panic_in_an_abandoned_item_does_not_stop_the_pool() {
    let pool = pool::<usize>(2, 2, Arc::new(VirtualClock::new()));
    let seen = Arc::clone(&pool);
    let work = Arc::new(move |_: usize| -> usize {
        lock_pool(&seen).slots[0].abandoned = true;
        panic!("item 0, after it was abandoned")
    });
    let mut handles = Vec::new();
    assert!(spawn_watched_worker(&pool, &work, &mut handles));
    assert_eq!(join_all(handles), vec![false]);
    let s = lock_pool(&pool);
    assert!(!s.stop);
    assert_eq!(s.slots[0].running, None);
}
