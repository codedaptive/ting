// codechi:test zit
use std::sync::{Arc, TryLockError};

use super::lock_pool::lock_pool;
use super::watched_test_support::pool;
use super::VirtualClock;

#[test]
fn holds_the_pools_own_lock() {
    let pool = pool::<usize>(1, 1, Arc::new(VirtualClock::new()));
    let s = lock_pool(&pool);
    assert!(matches!(pool.state.try_lock(), Err(TryLockError::WouldBlock)));
    drop(s);
    assert!(pool.state.try_lock().is_ok());
}

#[test]
fn returns_the_state_after_a_panic_poisoned_the_lock() {
    let pool = pool::<usize>(1, 1, Arc::new(VirtualClock::new()));
    let poisoner = std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let mut s = pool.state.lock().unwrap();
                s.next = 7;
                panic!("poison the pool's lock");
            })
            .join()
    });
    assert!(poisoner.is_err());
    assert!(pool.state.is_poisoned());
    assert_eq!(lock_pool(&pool).next, 7);
}
