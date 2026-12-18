// codechi:test rit
use std::sync::mpsc;
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use super::builder_test_support::idle_shared;
use super::cold_build_delay_wait::wait_cold_build_delay;

#[test]
fn a_stop_ends_the_wait_at_once() {
    let (shared, _) = idle_shared("cold-build-delay-stopping");
    shared.lock().stopping = true;
    // A stopping service never parks on an hour-long knob, and the wait says the stop ended it.
    let stopped = wait_cold_build_delay(&shared, "job", Duration::from_secs(3600), || {
        panic!("parked although the service is stopping")
    });
    assert!(stopped);
}

mod integration {
    use super::*;

    /// How long the stopped waiter may take to finish before the test fails: a failure bound, never a measurement.
    const FINISH_BOUND: Duration = Duration::from_secs(60);

    #[test]
    fn the_wait_lasts_at_least_its_delay() {
        let (shared, _) = idle_shared("cold-build-delay-lasts");
        let started = Instant::now();
        let stopped = wait_cold_build_delay(&shared, "job", Duration::from_millis(20), || {});
        // Proves the wait does not return early when nothing stops it; a lower bound only, so load cannot fail it.
        assert!(started.elapsed() >= Duration::from_millis(20), "{:?}", started.elapsed());
        assert!(!stopped, "the delay ran out, so no stop ended the wait");
    }

    #[test]
    fn a_stop_that_comes_during_the_wait_ends_it() {
        let (shared, _) = idle_shared("cold-build-delay-stop-during");
        let (parked_tx, parked_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let waiter = {
            let shared = Arc::clone(&shared);
            thread::spawn(move || {
                let stopped = wait_cold_build_delay(&shared, "job", Duration::from_secs(3600), || {
                    let _ = parked_tx.send(());
                });
                done_tx.send(stopped).unwrap();
            })
        };
        parked_rx.recv().unwrap();
        // The stop is set only after the waiter has parked: it held the lock from `parking` until its condition wait
        // released it, so this lock is had only once the waiter sits on the condition. Only the stop and its notify
        // can end an hour-long wait, so finishing with `true` proves a stop wakes a parked wait.
        let mut state = shared.lock();
        state.stopping = true;
        drop(state);
        shared.notify();
        assert!(done_rx.recv_timeout(FINISH_BOUND).unwrap());
        waiter.join().unwrap();
    }
}
