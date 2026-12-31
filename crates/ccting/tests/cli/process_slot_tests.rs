// codechi:test zut
//! Each test uses its own lock: an outside writer queued on the global slot could hold
//! the second reader, since std's RwLock does not promise reader admission while a writer waits.

use super::hold_slot::hold_slot;
use std::sync::{mpsc, RwLock};
use std::thread;
use std::time::Duration;

// This is a hang guard, not a performance bound.
const HANG_GUARD: Duration = Duration::from_secs(60);

#[test]
fn process_slot_recovers_after_a_panic_with_an_alone_guard() {
    static LOCK: RwLock<()> = RwLock::new(());
    let (done, received) = mpsc::channel();
    thread::spawn(move || {
        let panicked = thread::spawn(|| {
            let _slot = hold_slot(&LOCK, true);
            panic!("poison the alone slot");
        });
        assert!(panicked.join().is_err());

        drop(hold_slot(&LOCK, true));
        drop(hold_slot(&LOCK, false));
        done.send(()).unwrap();
    });
    received.recv_timeout(HANG_GUARD).unwrap();
}

#[test]
fn process_slot_shared_holders_coexist() {
    static LOCK: RwLock<()> = RwLock::new(());
    let slot = hold_slot(&LOCK, false);
    let (acquired, received) = mpsc::channel();
    thread::spawn(move || {
        let _slot = hold_slot(&LOCK, false);
        acquired.send(()).unwrap();
    });
    received.recv_timeout(HANG_GUARD).unwrap();
    drop(slot);
}

#[test]
fn process_slot_alone_excludes_shared_until_dropped() {
    static LOCK: RwLock<()> = RwLock::new(());
    let slot = hold_slot(&LOCK, true);
    let (started, starting) = mpsc::channel();
    let (acquired, received) = mpsc::channel();
    thread::spawn(move || {
        started.send(()).unwrap();
        let _slot = hold_slot(&LOCK, false);
        acquired.send(()).unwrap();
    });
    starting.recv_timeout(HANG_GUARD).unwrap();
    // Under load this pause can only produce a false pass, never a false failure.
    thread::sleep(Duration::from_millis(200));
    assert_eq!(received.try_recv(), Err(mpsc::TryRecvError::Empty));
    drop(slot);
    received.recv_timeout(HANG_GUARD).unwrap();
}
