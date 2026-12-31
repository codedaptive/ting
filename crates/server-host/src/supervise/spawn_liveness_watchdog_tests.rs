// codechi:test zut
use super::spawn_liveness_watchdog;
use std::sync::mpsc::channel;
use std::sync::{Arc, Mutex};
use std::time::Duration;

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
