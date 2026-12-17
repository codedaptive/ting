// codechi:test rit
use std::time::Instant;

use super::await_job_until::await_job_until;
use super::builder_test_support::idle_shared;
use ::watch_sync::WatchSyncError;

mod integration {
    use super::*;

    #[test]
    fn zit_a_passed_deadline_with_no_outcome_fails_at_once_and_counts_no_waiter() {
        let (shared, _) = idle_shared("await-until-passed");
        let state = shared.lock();
        // Taken before the call, so it has passed by the time the wait looks at it.
        let deadline = Instant::now();
        let (state, outcome) = await_job_until(&shared, state, "job", Some(deadline), &|_| None);
        assert_eq!(outcome, Err(WatchSyncError::Failed("the wait for the job outlasted its deadline".into())));
        assert!(state.waiters.is_empty(), "the waiter left: {:?}", state.waiters);
    }

    #[test]
    fn zit_a_recorded_outcome_wins_over_a_passed_deadline() {
        let (shared, _) = idle_shared("await-until-recorded");
        let mut state = shared.lock();
        state.outcomes.insert("job".into(), Err(WatchSyncError::Failed("seed failed".into())));
        let deadline = Instant::now();
        let (state, outcome) = await_job_until(&shared, state, "job", Some(deadline), &|_| None);
        assert_eq!(outcome, Err(WatchSyncError::Failed("seed failed".into())));
        assert!(state.waiters.is_empty() && state.outcomes.is_empty(), "the last waiter drops it");
    }

    #[test]
    fn zit_an_abandon_reason_wins_over_a_passed_deadline() {
        let (shared, _) = idle_shared("await-until-abandon");
        let state = shared.lock();
        let deadline = Instant::now();
        let (_state, outcome) = await_job_until(&shared, state, "job", Some(deadline), &|_| Some("released".into()));
        assert_eq!(outcome, Err(WatchSyncError::Failed("released".into())));
    }

    #[test]
    fn zit_a_waiter_follows_the_retry_to_its_outcome_and_each_waiter_counts_once() {
        // Rows as finish_job leaves them for n waiters on the failed job A: waiters A:n and B:n, A -> B, B's outcome.
        for waiters in [1usize, 2] {
            let (shared, _) = idle_shared(&format!("await-until-retry-{waiters}"));
            let mut state = shared.lock();
            state.waiters.insert("A".into(), waiters);
            state.waiters.insert("B".into(), waiters);
            state.retries.insert("A".into(), "B".into());
            state.outcomes.insert("B".into(), Ok(None));
            for left in (0..waiters).rev() {
                // Each waiter is already counted on A; the call counts it again on entry, so take that one off first.
                let counted = state.waiters["A"];
                if counted > 1 {
                    state.waiters.insert("A".into(), counted - 1);
                } else {
                    state.waiters.remove("A");
                }
                let (next, outcome) = await_job_until(&shared, state, "A", None, &|_| None);
                state = next;
                assert_eq!(outcome, Ok(None), "B's outcome ({waiters} waiters)");
                if left == 0 {
                    assert!(state.waiters.is_empty(), "{:?}", state.waiters);
                    assert!(state.outcomes.is_empty() && state.retries.is_empty(), "the last waiter empties it");
                } else {
                    assert_eq!(state.waiters.get("B"), Some(&1), "one waiter left on B");
                    assert_eq!(state.outcomes.get("B"), Some(&Ok(None)), "kept for the waiter still to come");
                    assert_eq!(state.retries.get("A").map(String::as_str), Some("B"));
                }
            }
        }
    }
}
