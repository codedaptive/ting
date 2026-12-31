// codechi:test zit
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use super::lock_pool::lock_pool;
use super::pool_slot::PoolSlot;
use super::wait_for_head::wait_for_head;
use super::watched_test_support::{pool, Recorder, Seen, ABANDONED};
use super::{PoolClock, VirtualClock};

const SECOND: Duration = Duration::from_secs(1);

fn tens(i: usize) -> usize {
    i * 10
}

fn running(i: usize, start: Duration) -> PoolSlot {
    PoolSlot { running: Some((i, start)), abandoned: false }
}

#[test]
fn returns_a_ready_head_without_asking_its_budget() {
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(1, 1, clock.clone());
    lock_pool(&pool).ready.insert(0, 42);
    let mut events = Recorder::new(&clock, Some(SECOND));
    let got = wait_for_head(&pool, &Arc::new(tens), &mut Vec::new(), &mut events, &mut BTreeMap::new(), 0);
    assert_eq!(got, Some(42));
    assert!(events.log.is_empty());
}

#[test]
fn reports_arrivals_for_later_items_only() {
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(4, 4, clock.clone());
    {
        let mut s = lock_pool(&pool);
        s.ready.extend([(1, 11), (3, 33)]);
        s.fresh.extend([0, 1, 3]);
    }
    let mut events = Recorder::new(&clock, Some(SECOND));
    let got = wait_for_head(&pool, &Arc::new(tens), &mut Vec::new(), &mut events, &mut BTreeMap::new(), 1);
    assert_eq!(got, Some(11));
    assert_eq!(events.log, vec![(Seen::Arrived(3), Duration::ZERO)]);
    let s = lock_pool(&pool);
    assert!(s.fresh.is_empty());
    assert_eq!(s.ready.keys().copied().collect::<Vec<_>>(), vec![3]);
}

#[test]
fn gives_none_once_the_pool_stopped() {
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(1, 1, clock.clone());
    {
        let mut s = lock_pool(&pool);
        s.stop = true;
        s.next = 1;
        s.slots.push(running(0, Duration::ZERO));
    }
    let mut events = Recorder::new(&clock, Some(SECOND));
    let got = wait_for_head(&pool, &Arc::new(tens), &mut Vec::new(), &mut events, &mut BTreeMap::new(), 0);
    assert_eq!(got, None);
    assert!(events.log.is_empty());
}

#[test]
fn runs_the_head_itself_when_every_thread_was_abandoned() {
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(3, 1, clock.clone());
    {
        let mut s = lock_pool(&pool);
        s.next = 2;
        s.delivered = 2;
        s.slots.push(PoolSlot { running: Some((1, Duration::ZERO)), abandoned: true });
    }
    let mut events = Recorder::new(&clock, Some(SECOND));
    let got = wait_for_head(&pool, &Arc::new(tens), &mut Vec::new(), &mut events, &mut BTreeMap::new(), 2);
    assert_eq!(got, Some(20));
    assert_eq!(lock_pool(&pool).next, 3);
    assert!(events.log.is_empty());
}

#[test]
fn asks_the_budget_once_then_is_late_at_start_plus_budget_and_abandons_at_three_budgets() {
    // Item 0 was taken at 2s with a 10s budget: late at 12s, abandoned at 2s + 3 x 10s = 32s.
    let clock = Arc::new(VirtualClock::new());
    clock.skip(2 * SECOND);
    let pool = pool::<usize>(1, 1, clock.clone());
    {
        let mut s = lock_pool(&pool);
        s.next = 1;
        s.slots.push(running(0, 2 * SECOND));
    }
    let mut events = Recorder::new(&clock, Some(10 * SECOND));
    let mut handles = Vec::new();
    let mut budgets = BTreeMap::new();
    let got = wait_for_head(&pool, &Arc::new(tens), &mut handles, &mut events, &mut budgets, 0);
    assert_eq!(got, Some(ABANDONED));
    assert_eq!(
        events.log,
        vec![
            (Seen::Budget(0), 2 * SECOND),
            (Seen::Late(0, 10 * SECOND), 12 * SECOND),
            (Seen::Abandoned(0, 30 * SECOND), 32 * SECOND),
        ]
    );
    assert_eq!(budgets, BTreeMap::from([(0, Some(10 * SECOND))]));
    {
        let s = lock_pool(&pool);
        assert!(s.slots[0].abandoned);
        assert_eq!(s.slots.len(), 2, "one replacement thread");
    }
    assert_eq!(handles.iter().map(|(slot, _)| *slot).collect::<Vec<_>>(), vec![1]);
    // The replacement finds no item left (`next` is `count`) and ends.
    handles.into_iter().for_each(|(_, handle)| handle.join().unwrap());
}

#[test]
fn a_budget_already_asked_is_not_asked_again() {
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(1, 1, clock.clone());
    {
        let mut s = lock_pool(&pool);
        s.next = 1;
        s.slots.push(running(0, Duration::ZERO));
    }
    let mut events = Recorder::new(&clock, Some(SECOND));
    let mut handles = Vec::new();
    let mut budgets = BTreeMap::from([(0, Some(4 * SECOND))]);
    let got = wait_for_head(&pool, &Arc::new(tens), &mut handles, &mut events, &mut budgets, 0);
    assert_eq!(got, Some(ABANDONED));
    assert_eq!(
        events.log,
        vec![(Seen::Late(0, 4 * SECOND), 4 * SECOND), (Seen::Abandoned(0, 12 * SECOND), 12 * SECOND)]
    );
    handles.into_iter().for_each(|(_, handle)| handle.join().unwrap());
}
