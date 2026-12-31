// codechi:test rit
use std::sync::Arc;
use std::time::Duration;

use super::client_shared::ClientShared;
use super::when_up::when_up;
use super::BuilderClientOptions;

fn shared() -> Arc<ClientShared> {
    Arc::new(ClientShared::new(BuilderClientOptions::new("/nonexistent")))
}

#[test]
fn an_up_builder_answers_at_once_and_a_stopped_client_never() {
    let shared = shared();
    shared.lock().up = true;
    assert!(when_up(&shared, shared.lock(), Duration::ZERO).1);
    let mut state = shared.lock();
    state.up = false;
    state.stopping = true;
    assert!(!when_up(&shared, state, Duration::from_secs(60)).1, "a stopping client does not wait");
}

mod integration {
    use super::*;

    #[test]
    fn the_wait_is_bounded() {
        let shared = shared();
        assert!(!when_up(&shared, shared.lock(), Duration::from_millis(1)).1);
    }

    #[test]
    fn a_builder_that_comes_up_while_waiting_is_taken() {
        let shared = shared();
        let state = shared.lock();
        let other = shared.clone();
        let announcer = std::thread::spawn(move || {
            other.lock().up = true;
            other.notify();
        });
        assert!(when_up(&shared, state, Duration::from_secs(10)).1);
        announcer.join().unwrap();
    }
}

#[test]
fn a_request_schedules_an_absent_builder_without_overriding_backoff() {
    let shared = shared();
    let (mut state, _) = when_up(&shared, shared.lock(), Duration::ZERO);
    assert!(state.restart_at.is_some());
    let later = std::time::Instant::now() + Duration::from_secs(5);
    state.restart_at = Some(later);
    assert_eq!(when_up(&shared, state, Duration::ZERO).0.restart_at, Some(later));
}
