// codechi:test zit
use std::time::{Duration, Instant};

use super::watch_sync_state_finish::{MAX_LOCK_RETRIES, MAX_SYNC_FAILURE_RETRIES};
use super::watch_sync_test_support::{changed, failed, locked, rescan, state, DEBOUNCE};
use ::shared::PROGRAM_NAME;

#[test]
fn a_commit_clears_the_covered_pending_files_seen_before_it_began() {
    let mut state = state();
    state.see("a.rs", 10);
    state.see("b.rs", 10);
    state.see("late.rs", 10);
    state.queue(&changed(&["a.rs", "late.rs"]));
    state.begin(Instant::now(), 20).unwrap();
    state.see("late.rs", 25);
    assert_eq!(state.finish(None, Instant::now()), None);
    let left: Vec<&String> = state.pending.keys().collect();
    assert_eq!(left, ["b.rs", "late.rs"], "b.rs was not in the sync; late.rs changed during it");
}

#[test]
fn a_full_commit_clears_every_file_seen_before_it_began() {
    let mut state = state();
    state.see("a.rs", 10);
    state.see("b.rs", 30);
    state.queue(&rescan());
    state.begin(Instant::now(), 20).unwrap();
    state.finish(None, Instant::now());
    assert_eq!(state.pending.keys().collect::<Vec<_>>(), ["b.rs"]);
}

#[test]
fn a_failure_keeps_everything_and_backs_off_exponentially() {
    let mut state = state();
    let now = Instant::now();
    state.see("a.rs", 10);
    state.queue(&changed(&["a.rs"]));
    for n in 1..=MAX_LOCK_RETRIES {
        state.begin(now, 20).unwrap();
        assert_eq!(state.finish(Some(&locked()), now), None);
        assert_eq!(state.lock_retries, n);
        assert_eq!(state.retry_at, Some(now + DEBOUNCE * 2u32.pow(n - 1)));
        assert!(state.queued.contains("a.rs") && state.pending.contains_key("a.rs"));
        state.retry_at = None;
    }
}

#[test]
fn a_failed_full_sync_owes_another_full_sync() {
    let mut state = state();
    state.queue(&rescan());
    state.begin(Instant::now(), 1).unwrap();
    state.finish(Some(&failed("disk full")), Instant::now());
    assert!(state.needs_full);
}

#[test]
fn contention_past_the_budget_degrades_with_the_forks_text() {
    let mut state = state();
    let now = Instant::now();
    state.see("a.rs", 1);
    state.queue(&changed(&["a.rs"]));
    let mut reason = None;
    for _ in 0..=MAX_LOCK_RETRIES {
        state.retry_at = None;
        state.begin(now, 2).unwrap();
        reason = state.finish(Some(&locked()), now);
    }
    let reason = reason.expect("the sixth contended attempt degrades");
    assert!(reason.contains("file lock held by another process past the retry budget; auto-sync disabled"));
    assert!(reason.contains(&format!("Run `{PROGRAM_NAME} sync` once the other writer finishes")));
    assert!(state.stopped && state.degraded_by_lock);
    assert!(state.pending.is_empty() && state.queued.is_empty(), "degrade drops pending state");
}

#[test]
fn failures_past_the_budget_degrade_with_the_last_error_and_not_by_lock() {
    let mut state = state();
    let now = Instant::now();
    state.queue(&changed(&["bad.rs"]));
    let mut reason = None;
    for _ in 0..=MAX_SYNC_FAILURE_RETRIES {
        state.retry_at = None;
        state.begin(now, 2).unwrap();
        reason = state.finish(Some(&failed("extractor crashed on bad.rs")), now);
    }
    let reason = reason.unwrap();
    assert!(reason.contains("auto-sync failed 6 times in a row; auto-sync disabled"));
    assert!(reason.ends_with("Last error: extractor crashed on bad.rs"));
    assert!(state.stopped && !state.degraded_by_lock);
}

#[test]
fn a_clean_sync_resets_both_streaks_and_a_plain_failure_resets_contention() {
    let mut state = state();
    let now = Instant::now();
    state.queue(&changed(&["a.rs"]));
    for _ in 0..3 {
        state.retry_at = None;
        state.begin(now, 1).unwrap();
        state.finish(Some(&locked()), now);
    }
    state.retry_at = None;
    state.begin(now, 1).unwrap();
    state.finish(Some(&failed("blip")), now);
    assert_eq!((state.lock_retries, state.failure_retries), (0, 1));
    assert_eq!(state.retry_at, Some(now + DEBOUNCE));
    state.retry_at = None;
    state.begin(now, 1).unwrap();
    state.finish(None, now);
    assert_eq!((state.lock_retries, state.failure_retries, state.retry_at), (0, 0, None));
}

#[test]
fn the_full_catch_up_after_a_rearm_ends_the_recovery() {
    let mut state = state();
    state.degraded = Some("held".into());
    state.recovering = true;
    state.queue(&changed(&["a.rs"]));
    state.begin(Instant::now(), 1).unwrap();
    state.finish(None, Instant::now());
    assert!(state.recovering && state.degraded.is_some(), "a scoped sync is not the catch-up");
    state.queue(&rescan());
    state.begin(Instant::now(), 2).unwrap();
    state.queue(&rescan());
    state.finish(None, Instant::now());
    assert!(state.recovering, "another full sync was asked for during it");
    state.begin(Instant::now(), 3).unwrap();
    state.finish(None, Instant::now() + Duration::from_millis(1));
    assert!(!state.recovering && state.degraded.is_none());
}
