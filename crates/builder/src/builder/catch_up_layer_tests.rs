// codechi:test rit
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use super::builder_test_support::{idle_shared, recorded, LIMIT, LONG};
use super::finish_job::finish_job;
use super::service_state::ServiceState;
use super::catch_up_layer::catch_up_layer;
use super::hold::Hold;
use super::hold_phase::HoldPhase;
use super::root_key::root_key;
use super::service_shared::ServiceShared;
use super::CatchUpOutcome;
use crate::{BuilderQueue, JobKind, QueueClock};
use ::watch_sync::WatchSyncError;
use super::builder_test_support::default_key;
use ::repo_state::git::temp_dir;

mod integration {
    use super::*;

    struct TestClock(AtomicU64);

    impl QueueClock for TestClock {
        fn now_ms(&self) -> u64 {
            self.0.load(Ordering::SeqCst)
        }
    }

    #[derive(Clone, Copy)]
    enum RetryCase {
        Finished,
        ClaimFailed,
        Closed,
    }

    fn contended_catch_up(case: RetryCase) -> (String, Result<CatchUpOutcome, WatchSyncError>) {
        let dir = temp_dir("catch-up-retry-follow-root");
        let root = dir.to_string_lossy().into_owned();
        let recorded = recorded("catch-up-retry-follow", LONG);
        let clock = Arc::new(TestClock(AtomicU64::new(1_000)));
        let queue = BuilderQueue::open(&recorded.options.state_dir, clock.clone()).unwrap();
        let registry = ::store::registry::Registry::open_rebuilding(&recorded.options.state_dir, 0).unwrap();
        let shared = Arc::new(ServiceShared::new(recorded.options.clone(), ServiceState::new(queue), registry));
        let key = root_key(Path::new(&root));
        shared.lock().holds.insert(default_key(&key), Hold { phase: HoldPhase::Held, owner: true, ..Hold::opening(1) });
        let waiter_root = root.clone();
        let waiter_shared = shared.clone();
        let timeout = if matches!(case, RetryCase::ClaimFailed) { Duration::from_millis(300) } else { LONG };
        let waiter = std::thread::spawn(move || catch_up_layer(&waiter_shared, &waiter_root, timeout, None));
        let deadline = Instant::now() + LIMIT;
        let mut state = shared.lock();
        loop {
            if state.queue.state().waiting.iter().any(|job| job.kind == JobKind::CatchUp && state.waiters.contains_key(&job.id)) {
                break;
            }
            assert!(Instant::now() < deadline, "hang guard: catch-up waiter was not counted");
            state = shared.wait(state, Duration::from_millis(1));
        }
        if matches!(case, RetryCase::ClaimFailed) {
            state.queue.fail_submit_at = Some(state.queue.submits + 1);
        }
        let job = state.queue.lease_next().unwrap();
        if matches!(case, RetryCase::Closed) {
            state.queue.close();
        }
        finish_job(&mut state, &job, Err(WatchSyncError::LockUnavailable("held".into())), None);
        if matches!(case, RetryCase::Finished) {
            clock.0.store(2_000, Ordering::SeqCst);
            let retry = state.queue.lease_next().unwrap();
            finish_job(&mut state, &retry, Ok(None), None);
        }
        drop(state);
        shared.notify();
        let outcome = waiter.join().unwrap();
        (root, outcome)
    }

    #[test]
    fn retry_finished_before_the_waiter_follows_it_answers_caught_up() {
        assert_eq!(contended_catch_up(RetryCase::Finished).1, Ok(CatchUpOutcome::CaughtUp));
    }

    #[test]
    fn retry_with_failed_claim_is_followed_to_the_deadline() {
        assert_eq!(contended_catch_up(RetryCase::ClaimFailed).1, Ok(CatchUpOutcome::TimedOut));
    }

    #[test]
    fn contended_catch_up_without_a_retry_answers_failed() {
        let (root, outcome) = contended_catch_up(RetryCase::Closed);
        assert_eq!(
            outcome,
            Err(WatchSyncError::Failed(format!("the catch-up of {root} met another writer's lock and was not retried")))
        );
    }
}

fn held(name: &str) -> (Arc<ServiceShared>, String) {
    let (shared, _) = idle_shared(name);
    let key = root_key(Path::new("/r"));
    shared.lock().holds.insert(default_key(&key), Hold { phase: HoldPhase::Held, owner: true, ..Hold::opening(1) });
    (shared, key)
}

fn waiting_catch_ups(shared: &ServiceShared, key: &str) -> usize {
    shared.lock().queue.state().waiting.iter().filter(|job| job.kind == JobKind::CatchUp && job.root == key).count()
}

#[test]
fn a_root_not_held_is_not_held() {
    let (shared, _) = idle_shared("catch-up-layer-not-held");
    assert_eq!(
        catch_up_layer(&shared, "/nowhere", Duration::ZERO, None),
        Err(WatchSyncError::NotHeld("/nowhere is not held by the index builder".into()))
    );
}

#[test]
fn a_catch_up_still_waiting_at_the_bound_times_out_and_a_second_call_joins_it() {
    let (shared, key) = held("catch-up-layer-timed-out");
    assert_eq!(catch_up_layer(&shared, "/r", Duration::ZERO, None), Ok(CatchUpOutcome::TimedOut));
    assert_eq!(waiting_catch_ups(&shared, &key), 1, "the catch-up keeps waiting");
    assert_eq!(catch_up_layer(&shared, "/r", Duration::ZERO, None), Ok(CatchUpOutcome::TimedOut));
    assert_eq!(waiting_catch_ups(&shared, &key), 1, "the second call joined the waiting catch-up");
}
