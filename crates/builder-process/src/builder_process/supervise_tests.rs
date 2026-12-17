// codechi:test rit
use std::sync::Arc;
use std::time::Instant;

use super::builder_client_test_support::{script, ANSWERING, LIMIT};
use super::client_shared::ClientShared;
use super::supervise::supervise;

#[test]
fn a_stopping_client_starts_nothing_and_returns() {
    let shared = Arc::new(ClientShared::new(script(ANSWERING).0));
    {
        let mut state = shared.lock();
        state.restart_at = Some(Instant::now());
        state.stopping = true;
    }
    supervise(shared.clone());
    assert!(shared.lock().child.is_none());
}

mod integration {
    use super::*;

    #[test]
    fn a_due_restart_starts_the_builder_and_a_stop_ends_the_thread() {
        let shared = Arc::new(ClientShared::new(script(ANSWERING).0));
        shared.lock().restart_at = Some(Instant::now());
        let supervising = shared.clone();
        let thread = std::thread::spawn(move || supervise(supervising));
        let deadline = Instant::now() + LIMIT;
        let mut state = shared.lock();
        while state.child.is_none() && Instant::now() < deadline {
            state = shared.wait(state, LIMIT);
        }
        assert!(state.child.is_some(), "the builder was started");
        assert_eq!(state.restart_at, None, "the restart was taken");
        state.stopping = true;
        // Closing its stdin ends the stand-in.
        state.child.as_mut().unwrap().stdin = None;
        drop(state);
        shared.notify();
        thread.join().unwrap();
    }
}
