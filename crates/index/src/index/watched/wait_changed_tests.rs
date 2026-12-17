// codechi:test zit
use std::sync::{Arc, TryLockError};
use std::time::Duration;

use super::lock_pool::lock_pool;
use super::wait_changed::wait_changed;
use super::watched_test_support::pool;
use super::{PoolClock, SystemClock, VirtualClock};

#[test]
fn a_timed_wait_on_a_skipping_clock_returns_at_once_with_the_clock_moved_by_left() {
    let clock = Arc::new(VirtualClock::new());
    let pool = pool::<usize>(1, 1, clock.clone());
    let s = wait_changed(&pool, lock_pool(&pool), Some(Duration::from_millis(250)));
    assert!(matches!(pool.state.try_lock(), Err(TryLockError::WouldBlock)));
    drop(s);
    assert_eq!(clock.now(), Duration::from_millis(250));
}

#[test]
fn a_timed_wait_on_a_real_clock_lets_go_of_the_lock_until_a_thread_signals() {
    // The signalling thread can take the lock only while `wait_changed` waits on the condvar; an hour is far past
    // any run, so the wait ends at the signal. A wakeup without one waits again; a wait that kept the lock never
    // sees `next` change and the bounded loop ends without it.
    let pool = pool::<usize>(1, 1, Arc::new(SystemClock::new()));
    let mut s = lock_pool(&pool);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            lock_pool(&pool).next = 1;
            pool.changed.notify_all();
        });
        for _ in 0..1000 {
            if s.next == 1 {
                break;
            }
            s = wait_changed(&pool, s, Some(Duration::from_secs(3600)));
        }
        assert_eq!(s.next, 1);
        drop(s);
    });
}
