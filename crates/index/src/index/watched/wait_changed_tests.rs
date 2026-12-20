// codechi:test zit
use std::sync::{Arc, TryLockError};
use std::time::Duration;

use super::lock_pool::lock_pool;
use super::wait_changed::wait_changed;
use super::watched_test_support::pool;
use super::{PoolClock, VirtualClock};

#[test]
fn a_timed_wait_on_a_skipping_clock_returns_at_once_with_the_clock_moved_by_left() {
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(1, 1, clock.clone());
    let s = wait_changed(&pool, lock_pool(&pool), Some(Duration::from_millis(250)));
    assert!(matches!(pool.state.try_lock(), Err(TryLockError::WouldBlock)));
    drop(s);
    assert_eq!(clock.now(), Duration::from_millis(250));
}
