// codechi:test rit
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc;
use std::time::Duration;

use ::extract_base::ExtractCancel;

use super::with_cancel_mirror_waiting;

#[test]
fn the_poll_thread_sets_the_token_while_run_is_still_working() {
    let token = ExtractCancel::new();
    let flag = AtomicBool::new(false);
    let (tick, ticks) = mpsc::channel::<()>();
    let (seen, seen_events) = mpsc::channel::<()>();
    let mut calls = 0;
    let wait = move |_: &mpsc::Receiver<()>| {
        calls += 1;
        if calls > 1 {
            let _ = seen.send(());
        }
        ticks.recv().is_ok()
    };
    with_cancel_mirror_waiting(Some(&flag), &token, wait, || {
        assert!(!token.is_set());
        flag.store(true, Ordering::SeqCst);
        let _ = tick.send(());
        drop(tick);
        let polled = seen_events.recv_timeout(Duration::from_secs(10));
        assert!(polled.is_ok(), "the mirror thread polled again after the flag was set");
        assert!(token.is_set(), "the poll thread set the token before run returned");
    });
}
