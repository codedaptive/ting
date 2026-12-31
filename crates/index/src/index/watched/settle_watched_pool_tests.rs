// codechi:test zit
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::Arc;
use std::time::Duration;

use super::lock_pool::lock_pool;
use super::pool_slot::PoolSlot;
use super::settle_watched_pool::settle_watched_pool;
use super::watched_test_support::{pool, Recorder, Seen};
use super::{PoolClock, VirtualClock};

#[test]
fn stops_the_pool_and_drops_results_not_handed_over() {
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(4, 4, clock.clone());
    lock_pool(&pool).ready.insert(3, 30);
    let mut events = Recorder::new(&clock, None);
    settle_watched_pool(&pool, Vec::new(), &mut events, &mut BTreeMap::new());
    let s = lock_pool(&pool);
    assert!(s.stop);
    assert!(s.ready.is_empty());
    assert!(events.log.is_empty());
}

#[test]
fn leaves_an_item_past_three_budgets_unjoined() {
    // Item 1 started at 0 with a 10s budget: the pool waits until 30s, then leaves its thread. That thread panics,
    // so joining it would raise the panic out of the settle.
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(2, 2, clock.clone());
    lock_pool(&pool).slots.push(PoolSlot { running: Some((1, Duration::ZERO)), abandoned: false });
    let stuck = std::thread::spawn(|| panic!("the stuck item"));
    let mut events = Recorder::new(&clock, Some(Duration::from_secs(10)));
    settle_watched_pool(&pool, vec![(0, stuck)], &mut events, &mut BTreeMap::new());
    assert_eq!(events.log, vec![(Seen::Budget(1), Duration::ZERO)]);
    assert_eq!(clock.now(), Duration::from_secs(30));
    assert!(lock_pool(&pool).slots[0].abandoned);
}

#[test]
fn raises_the_first_joined_threads_panic() {
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(2, 2, clock.clone());
    lock_pool(&pool).slots.extend([PoolSlot::default(), PoolSlot::default()]);
    let handles = vec![
        (0, std::thread::spawn(|| std::panic::panic_any("first"))),
        (1, std::thread::spawn(|| std::panic::panic_any("second"))),
    ];
    let mut events = Recorder::new(&clock, None);
    let raised = catch_unwind(AssertUnwindSafe(|| {
        settle_watched_pool(&pool, handles, &mut events, &mut BTreeMap::new());
    }));
    let payload = raised.expect_err("a joined thread's panic is raised again");
    assert_eq!(payload.downcast_ref::<&str>(), Some(&"first"));
}
