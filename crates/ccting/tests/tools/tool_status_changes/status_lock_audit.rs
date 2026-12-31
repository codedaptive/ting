// codechi:test zut
//! The `status_calls()` guard serializes tests to avoid competition for sync's measurement capacity.
//! This checks that another caller can acquire the lock after a panic: `status_calls()` recovers a poisoned lock.

use super::status_calls::status_calls;

#[test]
fn the_status_lock_survives_a_test_that_panicked_holding_it() {
    let holder = std::thread::spawn(|| {
        let _status = status_calls();
        panic!("a status test failed while holding the status lock");
    });
    assert!(holder.join().is_err());
    drop(status_calls());
}
