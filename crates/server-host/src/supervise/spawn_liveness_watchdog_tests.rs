// codechi:test zut
use super::spawn_liveness_watchdog;
use super::spawn_liveness_watchdog::silence_past_timeout;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[test]
fn a_heartbeat_that_keeps_coming_is_left_alone() {
    let timeout = Duration::from_millis(500);
    // Model 100 ms between beats against a 500 ms timeout, like the default 2 s sleep against 60 s.
    for now in (0_u64..=2_000).step_by(100) {
        assert_eq!(silence_past_timeout(timeout, now.saturating_sub(100), now), None);
    }
    assert_eq!(silence_past_timeout(timeout, 0, 500), None);
}

#[test]
fn silence_past_the_timeout_is_reported_and_a_future_beat_is_not() {
    let timeout = Duration::from_millis(500);
    assert_eq!(silence_past_timeout(timeout, 0, 501), Some(Duration::from_millis(501)));
    assert_eq!(silence_past_timeout(timeout, 501, 0), None);
}

#[test]
fn a_heartbeat_stuck_on_the_shared_state_is_reported_once() {
    let shared = Arc::new(Mutex::new(()));
    let held = shared.lock().unwrap();
    let (fired, heard) = channel();
    let timeout = Duration::from_millis(100);
    let beat = {
        let shared = shared.clone();
        move || drop(shared.lock())
    };
    spawn_liveness_watchdog(timeout, beat, move |stalled| {
        fired.send(stalled).unwrap();
    });
    let stalled = heard.recv_timeout(Duration::from_secs(5)).unwrap();
    assert!(stalled > timeout, "{stalled:?}");
    // on_wedged is FnOnce and the watcher returns, dropping the sender.
    assert_eq!(heard.recv(), Err(std::sync::mpsc::RecvError));
    drop(held);
}
